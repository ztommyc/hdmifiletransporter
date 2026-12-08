/*!
# HDMI File Transporter
The HDMI File Transporter is a Rust library that inject the content of a single file into a single video file. The library
allows the reverse by reading the video content and export the content of the original file.

# Goals

The goals are:
1. Injecting content into a video format to transfer the content using HDMI (or other display port)
2. Extracting the content (text, zip file, etc) from the video and consuming it from another computer.

# Streaming

`execute_with_video_options` uses the streaming pipeline: injection reads the
input file one payload page at a time and writes each frame immediately, while
extraction registers and decodes one frame at a time. Peak memory no longer
scales with the number of frames. The batch helpers (`data_to_frames`,
`frames_to_video`, `video_to_frames`, `frames_to_data`) remain available for
compatibility and tests.

# Examples

## Injecting a file into a video

```no_run
use hdmifiletransporter::execute_with_video_options;
use hdmifiletransporter::options::{VideoOptions, InjectOptions, AlgoFrame};

let options = VideoOptions::InjectInVideo({
    InjectOptions {
        file_path: "/your/file/here.zip".to_string(),
        output_video_file: "/your/video.mkv".to_string(),
        fps: 30,
        width: 1920,
        height: 1080,
        size: 1,
        algo: AlgoFrame::RGB,
        show_progress: false
    }
});
let _ = execute_with_video_options(options);
```

## Extract the file from the video

```no_run
use hdmifiletransporter::execute_with_video_options;
use hdmifiletransporter::options::{VideoOptions, ExtractOptions, AlgoFrame};

let options = VideoOptions::ExtractFromVideo({
    ExtractOptions {
        video_file_path:"/your/video.mkv".to_string(),
        extracted_file_path: "/your/file/here.zip".to_string(),
        fps: 30,
        width: 1920,
        height: 1080,
        size: 1,
        algo: AlgoFrame::RGB,
        show_progress: false
    }
});
let _ = execute_with_video_options(options);
```
*/

mod bitlogics;
#[cfg(feature = "opencv-backend")]
mod extractionlogics;
#[cfg(not(feature = "opencv-backend"))]
mod extractionlogics_stub;
mod injectionextraction;
#[cfg(feature = "opencv-backend")]
mod injectionlogics;
#[cfg(not(feature = "opencv-backend"))]
mod injectionlogics_stub;
mod instructionlogics;
pub mod options;
#[cfg(feature = "opencv-backend")]
mod videoframe;
#[cfg(not(feature = "opencv-backend"))]
mod videoframe_stub;

// Re-export for external access (main.rs). These also bring the streaming
// entry points into this module's scope, so no separate private `use` is needed.
#[cfg(feature = "opencv-backend")]
pub use crate::extractionlogics::{
    data_to_files, extract_streaming, extract_streaming_to_file, frames_to_data, register_frame,
    video_to_frames, StreamDecoder,
};
#[cfg(not(feature = "opencv-backend"))]
pub use crate::extractionlogics_stub::{
    data_to_files, extract_streaming, extract_streaming_to_file, frames_to_data, video_to_frames,
};
pub use crate::injectionextraction::{content_cell_xy, frame_capacity, HEADER_BITS};
#[cfg(feature = "opencv-backend")]
pub use crate::injectionlogics::{
    bytes_per_frame_for, create_starting_frame, data_to_frames, encode_data_frame, file_to_data,
    frames_to_video, inject_file_streaming, inject_streaming, page_payload, FramePayloadReader,
};
#[cfg(not(feature = "opencv-backend"))]
pub use crate::injectionlogics_stub::{
    create_starting_frame, data_to_frames, file_to_data, frames_to_video, inject_file_streaming,
    inject_streaming,
};
pub use crate::instructionlogics::{FrameHeader, FrameType, Instruction};
pub use crate::options::{extract_options, CliData, ExtractOptions, InjectOptions, VideoOptions};
#[cfg(feature = "opencv-backend")]
pub use crate::videoframe::VideoFrame;
#[cfg(not(feature = "opencv-backend"))]
pub use crate::videoframe_stub::VideoFrame;

/// Execute video logics
/// Two executions possible: inject a file into a video or extract it.
///
/// Both directions now run streaming: injection never materializes all frames,
/// and extraction never materializes all captured frames. Returns an error
/// describing the failure so the caller can react instead of silently continuing.
pub fn execute_with_video_options(options: VideoOptions) -> Result<(), String> {
    match options {
        VideoOptions::InjectInVideo(n) => inject_file_streaming(&n)?,
        VideoOptions::ExtractFromVideo(n) => extract_streaming_to_file(&n)?,
    }
    Ok(())
}
