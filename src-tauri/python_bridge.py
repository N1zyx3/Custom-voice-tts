#!/usr/bin/env python3
"""Python bridge used by the Tauri backend to run Qwen3-TTS voice cloning."""

import argparse
import json
import shutil
import subprocess
import sys
import tempfile
from pathlib import Path

MODEL_ID = "Qwen/Qwen3-TTS-12Hz-1.7B-Base"
REF_SAMPLE_RATE = 24000
AUDIO_EXTS = {".wav", ".mp3", ".flac", ".m4a", ".ogg", ".opus", ".aiff"}


def log(message: str) -> None:
    print(message, file=sys.stderr)


def normalize_reference_audio(audio_path: Path) -> Path:
    """Convert reference audio to a 24 kHz mono WAV using ffmpeg."""
    if not audio_path.exists():
        raise FileNotFoundError(f"Reference audio not found: {audio_path}")

    if audio_path.suffix.lower() not in AUDIO_EXTS:
        raise ValueError(f"Unsupported audio format: {audio_path.suffix}")

    if audio_path.suffix.lower() == ".wav":
        return audio_path

    ffmpeg = shutil.which("ffmpeg")
    if not ffmpeg:
        raise RuntimeError(
            "ffmpeg was not found in PATH. Install ffmpeg or use a .wav reference file."
        )

    tmp_dir = Path(tempfile.gettempdir()) / "custom-voice-tts-ref"
    tmp_dir.mkdir(parents=True, exist_ok=True)
    out_path = tmp_dir / f"ref-{audio_path.stem}.wav"

    result = subprocess.run(
        [
            ffmpeg,
            "-y",
            "-loglevel",
            "error",
            "-i",
            str(audio_path),
            "-ar",
            str(REF_SAMPLE_RATE),
            "-ac",
            "1",
            str(out_path),
        ],
        capture_output=True,
        text=True,
    )

    if result.returncode != 0 or not out_path.exists():
        raise RuntimeError(
            f"ffmpeg failed to convert {audio_path}: {result.stderr.strip()}"
        )

    return out_path


def read_required_text(path: Path, label: str) -> str:
    if not path.exists():
        raise FileNotFoundError(f"{label} not found: {path}")

    text = path.read_text(encoding="utf-8").strip()
    if not text:
        raise ValueError(f"{label} is empty")

    return text


def load_runtime():
    try:
        import torch
        import soundfile as sf
        from qwen_tts import Qwen3TTSModel
    except ImportError as error:
        raise RuntimeError(
            "Required Python packages are not installed. "
            "Run: pip install torch torchaudio qwen-tts soundfile"
        ) from error

    return torch, sf, Qwen3TTSModel


def resolve_device(requested: str, torch) -> str:
    if requested != "auto":
        return requested
    if torch.cuda.is_available():
        return "cuda:0"
    return "cpu"


def main() -> int:
    parser = argparse.ArgumentParser(description="Qwen3-TTS voice cloning bridge")
    parser.add_argument("--text-file", required=True, help="UTF-8 file with text to speak")
    parser.add_argument("--ref-audio", required=True, help="Reference audio file")
    parser.add_argument(
        "--ref-text-file", required=True, help="UTF-8 file with reference transcript"
    )
    parser.add_argument("--output", required=True, help="Output WAV path")
    parser.add_argument("--model", default=MODEL_ID, help="Hugging Face model id")
    parser.add_argument(
        "--device",
        default="auto",
        choices=["auto", "cpu", "cuda:0", "cuda", "mps"],
        help="Inference device",
    )
    args = parser.parse_args()

    text_path = Path(args.text_file)
    ref_text_path = Path(args.ref_text_file)
    ref_audio_path = Path(args.ref_audio)
    output_path = Path(args.output)

    try:
        text = read_required_text(text_path, "Input text")
        ref_text = read_required_text(ref_text_path, "Reference text")
        ref_wav = normalize_reference_audio(ref_audio_path)

        torch, sf, Qwen3TTSModel = load_runtime()
        device = resolve_device(args.device, torch)
        dtype = torch.bfloat16 if device.startswith("cuda") else torch.float32

        log(f"Loading {args.model} on {device}...")
        model = Qwen3TTSModel.from_pretrained(
            args.model,
            device_map=device,
            dtype=dtype,
        )

        log("Generating voice clone...")
        wavs, sample_rate = model.generate_voice_clone(
            text=text,
            language="Auto",
            ref_audio=str(ref_wav),
            ref_text=ref_text,
        )

        if not wavs:
            raise RuntimeError("The model returned no audio")

        output_path.parent.mkdir(parents=True, exist_ok=True)
        sf.write(str(output_path), wavs[0], sample_rate)

        duration_ms = int(len(wavs[0]) / sample_rate * 1000)
        print(
            json.dumps(
                {
                    "output": str(output_path.resolve()),
                    "sample_rate": sample_rate,
                    "duration_ms": duration_ms,
                }
            )
        )
        return 0
    except Exception as error:  # noqa: BLE001 - bridge must report any failure
        log(f"Voice synthesis failed: {error}")
        return 1


if __name__ == "__main__":
    raise SystemExit(main())
