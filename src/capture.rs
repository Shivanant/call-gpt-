/// Screen capture module.
/// Runs on a dedicated OS thread (scrap uses raw DXGI pointers, not Send).
/// Broadcasts JPEG frames via a tokio watch channel.
use scrap::{Capturer, Display};
use std::io::ErrorKind;
use std::sync::Arc;
use std::thread;
use std::time::{Duration, Instant};
use tokio::sync::watch;

use crate::config::{CAPTURE_FPS, CAPTURE_QUALITY, CAPTURE_SCALE};

pub struct ScreenInfo {
    pub width: usize,
    pub height: usize,
}

/// Query screen dimensions, then spawn the capture thread.
/// Returns screen info + a receiver for JPEG frames.
pub fn start_capture_thread() -> Result<(ScreenInfo, watch::Receiver<Arc<Vec<u8>>>), Box<dyn std::error::Error>> {
    // Query display info on the main thread (just for dimensions)
    let display = Display::primary()?;
    let width = display.width();
    let height = display.height();
    drop(display); // Release before spawning

    let (tx, rx) = watch::channel(Arc::new(Vec::new()));

    // Capture thread creates its own Display + Capturer (avoids Send issues)
    thread::spawn(move || {
        capture_loop(width, height, tx);
    });

    Ok((ScreenInfo { width, height }, rx))
}

fn capture_loop(width: usize, height: usize, tx: watch::Sender<Arc<Vec<u8>>>) {
    // Create display and capturer on this thread
    let display = match Display::primary() {
        Ok(d) => d,
        Err(e) => {
            eprintln!("Capture thread: failed to get display: {}", e);
            return;
        }
    };
    let mut capturer = match Capturer::new(display) {
        Ok(c) => c,
        Err(e) => {
            eprintln!("Capture thread: failed to create capturer: {}", e);
            return;
        }
    };

    let frame_interval = Duration::from_millis(1000 / CAPTURE_FPS as u64);

    loop {
        let start = Instant::now();

        // Grab a frame (retry on WouldBlock)
        let frame = loop {
            match capturer.frame() {
                Ok(f) => break Some(f),
                Err(e) if e.kind() == ErrorKind::WouldBlock => {
                    thread::sleep(Duration::from_millis(1));
                    continue;
                }
                Err(e) => {
                    eprintln!("Capture error: {}", e);
                    thread::sleep(Duration::from_millis(50));
                    break None;
                }
            }
        };

        let frame = match frame {
            Some(f) if !f.is_empty() => f,
            _ => continue,
        };

        // BGRA → RGB
        let stride = frame.len() / height;
        let mut rgb = Vec::with_capacity(width * height * 3);
        for y in 0..height {
            for x in 0..width {
                let offset = y * stride + x * 4;
                rgb.push(frame[offset + 2]); // R
                rgb.push(frame[offset + 1]); // G
                rgb.push(frame[offset]);     // B
            }
        }

        // Scale
        let (out_w, out_h, rgb_data) = if (CAPTURE_SCALE - 1.0).abs() > 0.01 {
            let new_w = (width as f32 * CAPTURE_SCALE) as usize;
            let new_h = (height as f32 * CAPTURE_SCALE) as usize;
            let scaled = simple_resize(&rgb, width, height, new_w, new_h);
            (new_w, new_h, scaled)
        } else {
            (width, height, rgb)
        };

        // Encode JPEG
        let mut jpeg_buf = Vec::new();
        let encoder = jpeg_encoder::Encoder::new(&mut jpeg_buf, CAPTURE_QUALITY as u8);
        match encoder.encode(&rgb_data, out_w as u16, out_h as u16, jpeg_encoder::ColorType::Rgb) {
            Ok(()) => {
                if tx.send(Arc::new(jpeg_buf)).is_err() {
                    break; // All receivers dropped
                }
            }
            Err(e) => {
                eprintln!("JPEG encode error: {}", e);
            }
        }

        // Maintain target FPS
        let elapsed = start.elapsed();
        if elapsed < frame_interval {
            thread::sleep(frame_interval - elapsed);
        }
    }
}

/// Get the current mouse cursor position on screen (Windows).
pub fn get_cursor_pos() -> (i32, i32) {
    #[repr(C)]
    struct POINT {
        x: i32,
        y: i32,
    }
    extern "system" {
        fn GetCursorPos(lp_point: *mut POINT) -> i32;
    }
    let mut pt = POINT { x: 0, y: 0 };
    unsafe {
        GetCursorPos(&mut pt);
    }
    (pt.x, pt.y)
}

/// Nearest-neighbor downscale.
fn simple_resize(src: &[u8], src_w: usize, src_h: usize, dst_w: usize, dst_h: usize) -> Vec<u8> {
    let mut dst = Vec::with_capacity(dst_w * dst_h * 3);
    for y in 0..dst_h {
        let src_y = y * src_h / dst_h;
        for x in 0..dst_w {
            let src_x = x * src_w / dst_w;
            let idx = (src_y * src_w + src_x) * 3;
            dst.push(src[idx]);
            dst.push(src[idx + 1]);
            dst.push(src[idx + 2]);
        }
    }
    dst
}
