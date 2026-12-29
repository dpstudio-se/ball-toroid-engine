#!/usr/bin/env python3
"""
Whisper multitask demo for Ball-Toroid Engine
Demonstrates the special token format for transcription and translation.

Requires:
    pip install faster-whisper
"""

from faster_whisper import WhisperModel
import sys

def main():
    if len(sys.argv) < 2:
        print("Usage: python whisper_demo.py <audio_file> [language] [task]")
        print("Example: python whisper_demo.py audio.wav sv translate")
        sys.exit(1)

    audio_path = sys.argv[1]
    language = sys.argv[2] if len(sys.argv) > 2 else "sv"
    task = sys.argv[3] if len(sys.argv) > 3 else "transcribe"

    print(f"Loading model...")
    model = WhisperModel("small", device="cpu", compute_type="int8")

    print(f"Processing: {audio_path}")
    print(f"Language: {language} | Task: {task}")
    print("-" * 50)

    segments, info = model.transcribe(
        audio_path,
        language=language,
        task=task,
        beam_size=5
    )

    print(f"Detected language: {info.language} (prob {info.language_probability:.2f})")
    print()

    for segment in segments:
        print(f"[{segment.start:6.2f}s -> {segment.end:6.2f}s] {segment.text}")

if __name__ == "__main__":
    main()
