# Whisper Multitask Token Format

Practical notes on using Whisper's multitask format inside the Ball-Toroid project.

## Special Tokens

| Token | Meaning |
|-------|---------|
| `<\|startoftranscript\|>` | Start of sequence |
| `<\|en\|>`, `<\|sv\|>`, … | Language code |
| `<\|transcribe\|>` | Transcribe in the same language |
| `<\|translate\|>` | Translate to English |
| `<\|notimestamps\|>` | No word-level timestamps |
| `<\|0.00\|>` | Timestamp token (when enabled) |

## Example Prompts

**Transcribe Swedish**
```
<|startoftranscript|><|sv|><|transcribe|><|notimestamps|>
```

**Translate Swedish to English**
```
<|startoftranscript|><|sv|><|translate|><|notimestamps|>
```

## Quick Start

```bash
pip install faster-whisper
python tools/whisper_demo.py audio.wav sv translate
```

See `tools/whisper_demo.py` for a ready-to-run example.

## Notes

- Translation is one-way (→ English).
- The same model weights handle all tasks; only the prompt tokens change.
- Recommended model size for multilingual work: `small` or larger.
