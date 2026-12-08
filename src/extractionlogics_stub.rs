use std::fs;

use crate::options::ExtractOptions;
use crate::videoframe_stub::VideoFrame;

/// Video decoding requires OpenCV.
pub fn video_to_frames(_extract_options: &ExtractOptions) -> Vec<VideoFrame> {
    Vec::new()
}

/// Frame decoding requires OpenCV-backed frame pixels.
pub fn frames_to_data(_extract_options: &ExtractOptions, _frames: Vec<VideoFrame>) -> Vec<u8> {
    panic!("frames_to_data requires the opencv-backend feature");
}

pub fn data_to_files(extract_options: &ExtractOptions, whole_movie_data: Vec<u8>) {
    fs::write(
        extract_options.extracted_file_path.clone(),
        whole_movie_data,
    )
    .expect("Writing file fail");
}

/// Streaming extraction requires OpenCV.
pub fn extract_streaming(_options: &ExtractOptions) -> Result<Vec<u8>, String> {
    Err("extract_streaming requires the opencv-backend feature".to_string())
}

/// Streaming extraction to a file requires OpenCV.
pub fn extract_streaming_to_file(_options: &ExtractOptions) -> Result<(), String> {
    Err("extract_streaming_to_file requires the opencv-backend feature".to_string())
}
