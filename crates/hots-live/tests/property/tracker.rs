use bolero::{TypeGenerator, check};
use hots_live::tracker::{Frame, TrackerEvent, TrackerTail};

use crate::tracker_support::{Chunked, TrackerScenario};

fn decode_all(frames: &[Frame]) -> Vec<(hots_live::tracker::GameLoop, TrackerEvent)> {
    frames
        .iter()
        .filter_map(|frame| Some((frame.game_loop(), TrackerEvent::decode(frame).unwrap()?)))
        .collect()
}

#[test]
fn a_stream_decodes_to_the_events_it_holds() {
    check!()
        .with_type::<TrackerScenario>()
        .for_each(|scenario| {
            let frames = TrackerTail::default().feed(&scenario.encode()).unwrap();
            let read: Vec<_> = frames.iter().map(|f| (f.game_loop(), f.id())).collect();
            assert_eq!(read, scenario.frames());
            let deltas = scenario.events.iter().map(|timed| timed.delta);
            let elapsed: Vec<u32> = deltas
                .scan(0, |time, delta| {
                    *time += delta;
                    Some(*time)
                })
                .collect();
            assert_eq!(
                frames
                    .iter()
                    .map(|f| f.game_loop().get())
                    .collect::<Vec<_>>(),
                elapsed
            );
            assert_eq!(decode_all(&frames), scenario.expected());
        });
}

#[test]
fn a_stream_fed_in_chunks_decodes_like_the_whole() {
    check!().with_type::<Chunked>().for_each(|chunked| {
        let mut tail = TrackerTail::default();
        let mut frames = Vec::new();
        let mut fed = 0;
        for piece in chunked.pieces() {
            frames.extend(tail.feed(&piece).unwrap());
            fed += piece.len();
            assert_eq!(tail.fed(), u64::try_from(fed).unwrap());
        }
        assert_eq!(decode_all(&frames), chunked.stream.expected());
        assert_eq!(frames.len(), chunked.stream.frames().len());
    });
}

/// A stream that is still being written: whole frames, then part of the next one.
#[derive(Debug, TypeGenerator)]
struct Growing {
    written: TrackerScenario,
    next: TrackerScenario,
    cut: usize,
}

#[test]
fn a_frame_cut_short_waits_for_its_end() {
    check!().with_type::<Growing>().for_each(|growing| {
        let mut bytes = growing.written.encode();
        let next = growing.next.encode();
        let cut = growing.cut % (next.len() + 1);
        bytes.extend_from_slice(&next[..cut]);

        let mut tail = TrackerTail::default();
        let frames = tail.feed(&bytes).unwrap();
        let mut all = growing.written.frames().len();
        // The whole frames of `next` that fit before the cut come out as well.
        let mut ready = TrackerTail::default().feed(&next[..cut]).unwrap().len();
        assert_eq!(frames.len(), all + ready);

        let rest = tail.feed(&next[cut..]).unwrap();
        all += growing.next.frames().len();
        ready += rest.len();
        assert_eq!(frames.len() + rest.len(), all);
        assert_eq!(ready, growing.next.frames().len());
    });
}
