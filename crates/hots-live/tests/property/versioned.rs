use std::collections::BTreeMap;

use bolero::{TypeGenerator, check};
use hots_live::format::versioned::{DecodeError, Reader};

use crate::versioned_support::Node;

#[test]
fn a_value_reads_back_as_written() {
    check!().with_type::<Node>().for_each(|node| {
        let bytes = node.to_bytes();
        let mut reader = Reader::new(&bytes);
        assert_eq!(reader.parse(), Ok(node.expected()));
        assert_eq!(
            reader.position(),
            bytes.len(),
            "the reader stops at the value's end"
        );
    });
}

/// Values written one after another, as a stream frames them.
#[derive(Debug, TypeGenerator)]
struct Row {
    #[generator(bolero::produce::<Vec<Node>>().with().len(0usize..=6))]
    values: Vec<Node>,
}

#[test]
fn values_in_a_row_read_back_with_the_position_at_each_boundary() {
    check!().with_type::<Row>().for_each(|row| {
        let mut bytes = Vec::new();
        let mut ends = Vec::new();
        for value in &row.values {
            value.encode(&mut bytes);
            ends.push(bytes.len());
        }
        let mut reader = Reader::new(&bytes);
        for (value, end) in row.values.iter().zip(ends) {
            assert_eq!(reader.parse(), Ok(value.expected()));
            assert_eq!(reader.position(), end);
        }
        assert_eq!(
            reader.parse(),
            Err(DecodeError::Truncated),
            "nothing left to read"
        );
    });
}

/// A value whose bytes break off before its end.
#[derive(Debug, TypeGenerator)]
struct CutValue {
    value: Node,
    cut: usize,
}

#[test]
fn a_value_cut_short_is_truncated_never_malformed() {
    check!()
        .with_type::<CutValue>()
        .for_each(|CutValue { value, cut }| {
            let bytes = value.to_bytes();
            let kept = &bytes[..cut % bytes.len()];
            // The bytes that are there are all valid: only more of them can finish the value.
            assert_eq!(Reader::new(kept).parse(), Err(DecodeError::Truncated));
        });
}

/// A value inside `depth` present-optional wrappers, as Blizzard wraps many fields.
#[derive(Debug, TypeGenerator)]
struct Wrapped {
    value: Node,
    #[generator(0usize..=3)]
    depth: usize,
    field: i64,
}

#[test]
fn accessors_see_through_optional_wrappers() {
    check!().with_type::<Wrapped>().for_each(|scenario| {
        let inner = scenario.value.expected();
        let wrapped = (0..scenario.depth).fold(scenario.value.clone(), |node, _| {
            Node::Optional(Some(Box::new(node)))
        });
        let wrapped = wrapped.expected();
        assert_eq!(wrapped.field(scenario.field), inner.field(scenario.field));
        assert_eq!(wrapped.as_int(), inner.as_int());
        assert_eq!(wrapped.as_array(), inner.as_array());
        assert_eq!(wrapped.as_blob(), inner.as_blob());
        assert_eq!(wrapped.as_str(), inner.as_str());
    });
}

#[test]
fn accessors_read_the_kind_they_name() {
    check!().with_type::<Node>().for_each(|node| {
        let value = node.expected();
        match node {
            Node::Byte(_) | Node::U32(_) | Node::U64(_) | Node::Vint(_) => {
                assert!(value.as_int().is_some());
            }
            Node::Blob(bytes) => {
                assert_eq!(value.as_blob(), Some(bytes.as_slice()));
                assert_eq!(value.as_str(), std::str::from_utf8(bytes).ok());
            }
            Node::Array(items) => assert_eq!(value.as_array().map(<[_]>::len), Some(items.len())),
            Node::Struct(fields) => {
                // Collecting keeps the last field with an id, as the stream does.
                let last: BTreeMap<i64, &Node> = fields.iter().map(|(id, f)| (*id, f)).collect();
                for (id, field) in last {
                    assert_eq!(value.field(id), Some(&field.expected()));
                }
            }
            Node::Optional(None) => {
                assert_eq!(value.as_int(), None);
                assert_eq!(value.field(0), None);
            }
            Node::Bits { .. } | Node::Choice(..) | Node::Optional(Some(_)) => {}
        }
        if !matches!(node, Node::Struct(_) | Node::Optional(Some(_))) {
            assert_eq!(value.field(0), None, "only a struct has fields");
        }
    });
}
