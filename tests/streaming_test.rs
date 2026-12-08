//! Regression tests for the streaming pipeline.
//!
//! The first three are pure in-memory checks that the streaming encoder and the
//! incremental decoder are byte-identical to the batch path. The last writes a
//! real FFV1/MKV through the streaming CLI path and reads it back.

// These tests exercise the OpenCV-backed encoder/decoder. Under
// `--no-default-features` the stub modules do not expose these symbols, so skip
// the whole integration-test crate there (the library still builds via stubs).
#![cfg(feature = "opencv-backend")]

use hdmifiletransporter::{
    bytes_per_frame_for, create_starting_frame, data_to_frames, encode_data_frame,
    extract_streaming_to_file, frames_to_data, inject_file_streaming,
    options::{AlgoFrame, ExtractOptions, InjectOptions},
    page_payload, StreamDecoder,
};

const W: u16 = 64;
const H: u16 = 64;
const S: u8 = 1;

fn algos() -> [AlgoFrame; 6] {
    [
        AlgoFrame::RGB,
        AlgoFrame::BW,
        AlgoFrame::Quantized(2),
        AlgoFrame::Quantized(4),
        AlgoFrame::Brightness(4),
        AlgoFrame::Brightness(8),
    ]
}

fn inject_opts(algo: AlgoFrame) -> InjectOptions {
    InjectOptions {
        file_path: String::new(),
        output_video_file: String::new(),
        fps: 30,
        width: W,
        height: H,
        size: S,
        algo,
        show_progress: false,
    }
}

fn extract_opts(algo: AlgoFrame) -> ExtractOptions {
    ExtractOptions {
        video_file_path: String::new(),
        extracted_file_path: String::new(),
        fps: 30,
        width: W,
        height: H,
        size: S,
        algo,
        show_progress: false,
    }
}

#[test]
fn test_encode_data_frame_is_pixel_identical_to_batch() {
    for algo in algos() {
        let io = inject_opts(algo);
        let bpf = bytes_per_frame_for(&io).unwrap();
        let data: Vec<u8> = (0..(bpf * 2 + 7)).map(|i| (i % 251) as u8).collect();
        let batch = data_to_frames(&io, data.clone());
        assert!(!batch.is_empty(), "algo={algo:?}");

        for (page, expected) in batch.iter().enumerate() {
            let payload = page_payload(&data, page, bpf);
            let streaming = encode_data_frame(&io, page, &payload);
            for y in 0..H {
                for x in 0..W {
                    let a = expected.read_coordinate_color(x, y);
                    let b = streaming.read_coordinate_color(x, y);
                    assert_eq!(
                        (a.r, a.g, a.b),
                        (b.r, b.g, b.b),
                        "algo={algo:?} page={page} pixel=({x},{y})"
                    );
                }
            }
        }
    }
}

#[test]
fn test_stream_decoder_matches_batch_decoder() {
    for algo in algos() {
        let io = inject_opts(algo);
        let eo = extract_opts(algo);
        let data: Vec<u8> = (0..600u32).map(|i| (i % 251) as u8).collect();
        let mut frames = vec![create_starting_frame(data.len() as u64, &io)];
        frames.extend(data_to_frames(&io, data.clone()));

        let from_batch = frames_to_data(&eo, frames.clone());
        assert_eq!(from_batch, data, "batch algo={algo:?}");

        let mut decoder = StreamDecoder::new(&eo);
        for frame in &frames {
            decoder.push_frame(frame);
        }
        assert_eq!(decoder.finish().unwrap(), data, "streaming algo={algo:?}");
    }
}

#[test]
fn test_stream_decoder_handles_duplicates_and_out_of_order() {
    let algo = AlgoFrame::BW;
    let io = inject_opts(algo);
    let eo = extract_opts(algo);
    let data: Vec<u8> = (0..600u32).map(|i| (i % 249) as u8).collect();
    let start = create_starting_frame(data.len() as u64, &io);
    let data_frames = data_to_frames(&io, data.clone());
    assert!(data_frames.len() >= 2);

    let mut decoder = StreamDecoder::new(&eo);
    decoder.push_frame(&data_frames[data_frames.len() - 1]);
    decoder.push_frame(&start);
    for frame in &data_frames {
        decoder.push_frame(frame);
    }
    decoder.push_frame(&data_frames[0]);

    assert_eq!(decoder.finish().unwrap(), data);
}

#[test]
fn test_streaming_file_round_trip() {
    // Match the existing real-video test: 6x6 cells on a 384x384 frame so the
    // 7-cell finder patterns survive the affine registration warp.
    let (rt_w, rt_h, rt_s): (u16, u16, u8) = (384, 384, 6);
    let dir = std::env::temp_dir().join(format!("hdmift_streaming_{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let input = dir.join("input.bin");
    let video = dir.join("stream.mkv");
    let output = dir.join("output.bin");

    let data: Vec<u8> = (0..1_000u32).map(|i| (i % 251) as u8).collect();
    std::fs::write(&input, &data).unwrap();

    let algo = AlgoFrame::BW;
    let io = InjectOptions {
        file_path: input.to_string_lossy().to_string(),
        output_video_file: video.to_string_lossy().to_string(),
        fps: 30,
        width: rt_w,
        height: rt_h,
        size: rt_s,
        algo,
        show_progress: false,
    };
    inject_file_streaming(&io).unwrap();

    let eo = ExtractOptions {
        video_file_path: video.to_string_lossy().to_string(),
        extracted_file_path: output.to_string_lossy().to_string(),
        fps: 30,
        width: rt_w,
        height: rt_h,
        size: rt_s,
        algo,
        show_progress: false,
    };
    extract_streaming_to_file(&eo).unwrap();

    assert_eq!(std::fs::read(&output).unwrap(), data);
    let _ = std::fs::remove_dir_all(&dir);
}
