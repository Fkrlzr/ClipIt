use crate::bins;
use std::process::Stdio;
use std::sync::OnceLock;

static DETECTED_ENCODER: OnceLock<String> = OnceLock::new();

pub fn detect_encoder() -> String {
    DETECTED_ENCODER
        .get_or_init(|| {
            let ff = bins::ffmpeg_path();
            for enc in ["h264_nvenc", "h264_qsv", "h264_amf"] {
                let ok = bins::cmd(&ff)
                    .args([
                        "-hide_banner",
                        "-loglevel",
                        "error",
                        "-f",
                        "lavfi",
                        "-i",
                        "color=black:s=256x256:d=0.2",
                        "-c:v",
                        enc,
                        "-f",
                        "null",
                        "-",
                    ])
                    .stdout(Stdio::null())
                    .stderr(Stdio::null())
                    .status()
                    .map(|s| s.success())
                    .unwrap_or(false);
                if ok {
                    return enc.to_string();
                }
            }
            "libx264".to_string()
        })
        .clone()
}

pub fn encoder_args(encoder: &str) -> Vec<&'static str> {
    match encoder {
        "h264_nvenc" => vec!["-c:v", "h264_nvenc", "-preset", "p5", "-rc", "vbr", "-cq", "21", "-b:v", "0"],
        "h264_qsv" => vec!["-c:v", "h264_qsv", "-preset", "faster", "-global_quality", "22"],
        "h264_amf" => vec!["-c:v", "h264_amf", "-quality", "speed", "-rc", "cqp", "-qp_i", "20", "-qp_p", "22"],
        _ => vec!["-c:v", "libx264", "-preset", "veryfast", "-crf", "21"],
    }
}
