export function formatTime(sec: number): string {
  if (!Number.isFinite(sec) || sec < 0) return "0:00";
  const s = Math.floor(sec);
  const h = Math.floor(s / 3600);
  const m = Math.floor((s % 3600) / 60);
  const rem = s % 60;
  if (h > 0) {
    return `${h}:${String(m).padStart(2, "0")}:${String(rem).padStart(2, "0")}`;
  }
  return `${String(m).padStart(2, "0")}:${String(rem).padStart(2, "0")}`;
}

export function formatEncoderLabel(enc: string): string {
  switch (enc) {
    case "h264_nvenc":
      return "NVENC";
    case "h264_qsv":
      return "QuickSync";
    case "h264_amf":
      return "AMF";
    default:
      return "CPU x264";
  }
}
