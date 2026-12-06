//! KeePassXC's part in the tests: a Secret Service on a private D-Bus that holds the
//! entries a test gives it, and opens DH-encrypted sessions as libsecret clients ask.

use std::collections::HashMap;
use std::io::{BufRead, BufReader};
use std::process::{Child, Command, Stdio};
use std::sync::{Arc, Mutex};

use aes::cipher::block_padding::Pkcs7;
use aes::cipher::{BlockModeEncrypt, KeyIvInit};
use hkdf::Hkdf;
use num_bigint::BigUint;
use serde::Serialize;
use sha2::Sha256;
use tempfile::TempDir;
use zbus::wire::Type;
use zbus::{OwnedObjectPath, OwnedVariant, Variant, interface};

/// An entry of the fake KeePassXC.
#[derive(Debug, Clone)]
pub(crate) struct Entry {
    pub(crate) attributes: Vec<(&'static str, &'static str)>,
    /// `None`: asking for it fails.
    pub(crate) secret: Option<&'static [u8]>,
    pub(crate) locked: bool,
}

impl Entry {
    /// The entry talent-peek looks for, holding `secret`.
    pub(crate) fn talent_peek(secret: &'static str) -> Self {
        Self {
            attributes: vec![("service", "talent-peek"), ("Title", "Talent Peek")],
            secret: Some(secret.as_bytes()),
            locked: false,
        }
    }
}

/// A private `dbus-daemon` with the fake Secret Service on it.
pub(crate) struct FakeKeyring {
    daemon: Child,
    address: String,
    _connection: zbus::Connection,
    _socket: TempDir,
}

impl FakeKeyring {
    pub(crate) fn holding(entries: &[Entry]) -> Self {
        Self::start(entries, false)
    }

    /// A Secret Service that fails every search.
    pub(crate) fn refusing_searches() -> Self {
        Self::start(&[], true)
    }

    fn start(entries: &[Entry], refuses_searches: bool) -> Self {
        let socket = tempfile::tempdir().unwrap();
        let mut daemon = Command::new("dbus-daemon")
            .args(["--session", "--nofork", "--print-address=1"])
            .arg(format!("--address=unix:dir={}", socket.path().display()))
            .stdout(Stdio::piped())
            .spawn()
            .expect("dbus-daemon (the dev shell has it)");
        let mut address = String::new();
        BufReader::new(daemon.stdout.take().unwrap())
            .read_line(&mut address)
            .unwrap();
        let address = address.trim().to_owned();

        let session_key = SessionKey::default();
        let items = entries
            .iter()
            .enumerate()
            .map(|(n, entry)| (item_path(n), entry.clone()))
            .collect::<Vec<_>>();
        let mut builder = zbus::connection::Builder::address(address.as_str())
            .name("org.freedesktop.secrets")
            .serve_at(
                "/org/freedesktop/secrets",
                Service {
                    items: items.clone(),
                    refuses_searches,
                    session_key: Arc::clone(&session_key),
                },
            );
        for (path, entry) in items {
            let item = Item {
                secret: entry.secret,
                session_key: Arc::clone(&session_key),
            };
            builder = builder.serve_at(path, item);
        }
        // The connection goes on serving on zruntime's helper thread once this returns.
        let connection = zruntime::block_on(builder.build()).unwrap();
        Self {
            daemon,
            address,
            _connection: connection,
            _socket: socket,
        }
    }

    /// What goes into `DBUS_SESSION_BUS_ADDRESS`.
    pub(crate) fn address(&self) -> &str {
        &self.address
    }
}

impl Drop for FakeKeyring {
    fn drop(&mut self) {
        let _ = self.daemon.kill();
        let _ = self.daemon.wait();
    }
}

fn item_path(n: usize) -> OwnedObjectPath {
    OwnedObjectPath::try_from(format!("/org/freedesktop/secrets/collection/test/{n}")).unwrap()
}

/// The AES key of the one session the fake opens.
type SessionKey = Arc<Mutex<Option<[u8; 16]>>>;

struct Service {
    items: Vec<(OwnedObjectPath, Entry)>,
    refuses_searches: bool,
    session_key: SessionKey,
}

/// The 1024-bit MODP group of RFC 2409, which the Secret Service's DH session uses.
const PRIME: &str = "\
    FFFFFFFFFFFFFFFFC90FDAA22168C234C4C6628B80DC1CD129024E088A67CC74\
    020BBEA63B139B22514A08798E3404DDEF9519B3CD3A431B302B0A6DF25F1437\
    4FE1356D6D51C245E485B576625E7EC6F44C42E9A637ED6B0BFF5CB6F406B7ED\
    EE386BFB5A899FA5AE9F24117C4B1FE649286651ECE65381FFFFFFFFFFFFFFFF";

/// `n` as the 128 big-endian bytes the session exchanges.
fn padded(n: &BigUint) -> Vec<u8> {
    let bytes = n.to_bytes_be();
    let mut padded = vec![0; 128 - bytes.len()];
    padded.extend(bytes);
    padded
}

#[interface(name = "org.freedesktop.Secret.Service")]
impl Service {
    fn open_session(&self, algorithm: &str, input: Variant<'_>) -> (OwnedVariant, OwnedObjectPath) {
        assert_eq!(algorithm, "dh-ietf1024-sha256-aes128-cbc-pkcs7");
        let prime = BigUint::parse_bytes(PRIME.as_bytes(), 16).unwrap();
        // A fixed private key: the fake protects nothing.
        let private = BigUint::from(1_234_567_890u64);
        let client = BigUint::from_bytes_be(&Vec::<u8>::try_from(input).unwrap());
        let shared = client.modpow(&private, &prime);
        let mut key = [0; 16];
        Hkdf::<Sha256>::new(None, &padded(&shared))
            .expand(&[], &mut key)
            .unwrap();
        *self.session_key.lock().unwrap() = Some(key);
        let public = BigUint::from(2u8).modpow(&private, &prime);
        (
            Variant::from(padded(&public)).try_to_owned().unwrap(),
            OwnedObjectPath::try_from("/org/freedesktop/secrets/session/1").unwrap(),
        )
    }

    #[expect(
        clippy::needless_pass_by_value,
        reason = "zbus hands an interface method its arguments by value"
    )]
    fn search_items(
        &self,
        attributes: HashMap<&str, &str>,
    ) -> zbus::fdo::Result<(Vec<OwnedObjectPath>, Vec<OwnedObjectPath>)> {
        if self.refuses_searches {
            return Err(zbus::fdo::Error::Failed("no searching today".into()));
        }
        let matching = self.items.iter().filter(|(_, entry)| {
            attributes
                .iter()
                .all(|(key, value)| entry.attributes.contains(&(*key, *value)))
        });
        let (locked, unlocked): (Vec<_>, Vec<_>) = matching.partition(|(_, entry)| entry.locked);
        let paths = |items: Vec<&(OwnedObjectPath, Entry)>| {
            items.into_iter().map(|(path, _)| path.clone()).collect()
        };
        Ok((paths(unlocked), paths(locked)))
    }
}

struct Item {
    secret: Option<&'static [u8]>,
    session_key: SessionKey,
}

/// A secret as the Secret Service hands it out, `(oayays)`.
#[derive(Serialize, Type)]
struct Secret {
    session: OwnedObjectPath,
    parameters: Vec<u8>,
    value: Vec<u8>,
    content_type: String,
}

#[interface(name = "org.freedesktop.Secret.Item")]
impl Item {
    fn get_secret(&self, session: OwnedObjectPath) -> zbus::fdo::Result<Secret> {
        let secret = self
            .secret
            .ok_or_else(|| zbus::fdo::Error::Failed("the entry does not open".into()))?;
        let key = self.session_key.lock().unwrap().expect("an open session");
        let iv = [7; 16];
        let value = cbc::Encryptor::<aes::Aes128>::new_from_slices(&key, &iv)
            .unwrap()
            .encrypt_padded_vec::<Pkcs7>(secret);
        Ok(Secret {
            session,
            parameters: iv.to_vec(),
            value,
            content_type: "text/plain".into(),
        })
    }
}
