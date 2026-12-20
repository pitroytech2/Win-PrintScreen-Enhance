# SmartSnip OCR assets

## PP-OCRv5 VI Synth – compressed recognition weights

Source: [dekthedev/PP-OCRv5-mobile-rec-vi-synth-RK3588](https://huggingface.co/dekthedev/PP-OCRv5-mobile-rec-vi-synth-RK3588), based on PaddleOCR Latin mobile recognition. [Apache License 2.0](ppocrv6-tiny/LICENSE.txt). Same Tiny detector as above. No network requests at runtime.

- ppocrv5_vi_rec.onnx (source): 7B024ADC9B764447ED81704BF845C84CEB493BDF69B2F0053AF2D29C184B84A3
- vi-synth/vi_dict.txt (unmodified): 0081E7F08724242C40CA7BE750260C158C2431A120DB5F7E1BDFF8A5AFABA76D
- vi-synth/vi.pack (modified by SmartSnip): DCDDCB2BE73A2477119D49C70D952AE4A4E3CF6271C7A649FB9D9CD7B80D7E59

Large constant FP32 tensors are stored in groups of 64 values as signed bytes with a shared FP32 peak/127 scale. The packed stream contains sequential little-endian (u32 prefix length, u32 group count) records, literal prefix bytes, then the scales followed by all signed weights. unpack_vi restores a valid 8,068,048-byte FP32 ONNX at load time. Quantization is lossy, not INT8 inference. Only assets, not screenshot data, are materialized under a temporary directory for RustO.

## SS102GLYPHVI — isolated screen glyph classifier

SmartSnip trains a binary MLP (145 → 96 → 32 → 1, ReLU hidden layers) on 75,594 synthetic samples rendered locally from UI fonts and symbol fonts, including uppercase and lowercase Vietnamese vowels in all six tones and both forms of đ. No screenshot data, font files or training images are packaged. The network distinguishes letter/digit-like shapes from symbols; it does not transcribe them.

- glyph.bin: 68,612 bytes, SHA256 89A905BCDE0398C81ECDDD118F55624B48FB9B9B7418E2879C82084B74533AD0. Each dense layer stores row-major weights then biases, little-endian float32.
- Training only: run tools/train_glyph.py from a scratch directory with Windows fonts, PyTorch CPU, NumPy and Pillow. Output is glyph.bin in the working directory. Font/library versions can change results; validate before replacing assets. No Python dependencies in the app.

## SS102SOLO — small-region glyph retry

- solo.bin: 179,160 bytes, SHA256 D4A958A8E2BB58277C73F0D64691C9EBAF3DA4C3D43FD9DB59647F29A839DE04. Dense 257 → 128 → 64 → 54, ReLU hidden layers, little-endian float32 weights then biases per layer. Class order in tools/train_solo.py and src/text_blur/solo.rs.
- 97,916 locally rendered font samples, no capture data. 1 negative class, 10 separate digits, 26 Latin base letters (Vietnamese case and tones folded), 17 punctuation/symbol classes. Only text bounds are consumed; this is not a transcription engine.
- Training: run tools/train_solo.py with Python, PyTorch CPU, Pillow and NumPy in a scratch directory on Windows. Check output before replacing assets/solo.bin. Generate independent font renderings with tools/solo_fixtures.py in a scratch directory. No font files or Python runtime embedded.
