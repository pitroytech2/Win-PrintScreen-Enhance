"""Train a small UI patch verifier (no screenshots; Windows fonts only)."""
from pathlib import Path
import string
import numpy as np
import torch
from PIL import Image, ImageDraw, ImageFont
from train_glyph import VI

def main():
    torch.manual_seed(105)
    torch.set_num_threads(4)
    rng = np.random.default_rng(105)
    inputs, labels = [], []
    size = 16
    grid = np.arange(size) * 2 + 1

    def sample(font, text, label):
        image = Image.new("L", (96, 64))
        ImageDraw.Draw(image).text((48, 32), text, font=font, anchor="mm", fill=255)
        pixels = np.asarray(image)
        y, x = np.nonzero(pixels >= max(1, pixels.max() * 0.33))
        if len(y) < 4:
            return
        w, h = x.max()-x.min()+1, y.max()-y.min()+1
        if w > h * 2.5 or h < 4:
            return
        patch = pixels[y.min()+(grid*h//32)[:, None], x.min()+grid*w//32]
        inputs.append([*(patch.flatten() / max(1, pixels.max())), w/h])
        labels.append(label)

    alphabet = list(VI)
    words = "và của lỗi về độ chữ đã ở gửi mở đó tự ngữ ấn ô ơ để từ tắt là số ảnh này đi ẩn giá tên cấp số đến với em có tại mã bấm OK an it to is on 12 99 100".split()
    symbols = list("✕✓×+←→↑↓↗↘↙↖↩○●◦•□■☆★◇▷◁⌁⋯⋮…<>=⊕⊗⊙✔✗") + ["...", "::", "⠿"]
    for family in "arial arialbd tahoma tahomabd segoeui segoeuib seguisb calibri calibrib verdana consola times".split():
        for px in range(11, 34, 2):
            font = ImageFont.truetype(family+".ttf", px)
            for c in alphabet + words + list(string.digits):
                sample(font, c, 1)
            for _ in range(120):
                sample(font, "".join(rng.choice(alphabet, rng.integers(2,4))), 1)
            for c in symbols:
                sample(font, c, 0)
    for family in ["segmdl2", "SegoeIcons", "seguisym"]:
        for px in [11, 13, 16, 19, 22, 25, 29, 34]:
            font = ImageFont.truetype(family+".ttf", px)
            base = 0x2190 if family=="seguisym" else 0xe700
            for code in range(base, base+2100):
                sample(font, chr(code), 0)
            for c in symbols:
                sample(font, c, 0)
    x = torch.tensor(np.array(inputs, dtype="float32"))
    y = torch.tensor(labels, dtype=torch.float32)
    net = torch.nn.Sequential(torch.nn.Linear(257,96), torch.nn.ReLU(), torch.nn.Linear(96,32), torch.nn.ReLU(), torch.nn.Linear(32,1))
    opt = torch.optim.AdamW(net.parameters(), lr=.003)
    loss_fn = torch.nn.BCEWithLogitsLoss()
    for _ in range(24):
        for idx in torch.randperm(len(y)).split(256):
            loss = loss_fn(net(x[idx]).flatten(), y[idx])
            opt.zero_grad()
            loss.backward()
            opt.step()
    print(len(y), loss.item())
    with Path("patch.bin").open("wb") as f:
        for param in net.parameters():
            f.write(param.detach().numpy().astype("<f4").tobytes())

if __name__ == "__main__":
    main()
