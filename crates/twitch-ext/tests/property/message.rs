use bolero::{TypeGenerator, check};
use twitch_ext::message::{Message, MessageTooLarge};

/// A text of one character repeated: one to four bytes each, around the limit.
#[derive(Debug, TypeGenerator)]
struct Text {
    char: char,
    #[generator(0usize..=6000)]
    repeat: usize,
}

#[test]
fn a_message_holds_at_most_5_kb() {
    check!().with_type::<Text>().for_each(|text| {
        let text = text.char.to_string().repeat(text.repeat);
        match Message::new(text.as_str()) {
            Ok(message) => {
                assert!(text.len() <= Message::MAX_LEN);
                assert_eq!(message.as_str(), text);
            }
            Err(MessageTooLarge { len }) => {
                assert!(text.len() > Message::MAX_LEN);
                assert_eq!(len, text.len());
            }
        }
    });
}

#[test]
fn the_limit_is_5120_bytes() {
    assert!(Message::new("x".repeat(5120)).is_ok());
    assert_eq!(
        Message::new("x".repeat(5121)),
        Err(MessageTooLarge { len: 5121 })
    );
}
