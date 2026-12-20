import string
import unicodedata
from pathlib import Path
from PIL import Image,ImageDraw,ImageFont
import numpy as np
import torch
from torch import nn

# Include every Vietnamese vowel/tone combination in both cases.
VI = ('aáàảãạăắằẳẵặâấầẩẫậeéèẻẽẹêếềểễệiíìỉĩị'
      'oóòỏõọôốồổỗộơớờởỡợuúùủũụưứừửữựyýỳỷỹỵđ')
VI = ''.join(dict.fromkeys(VI + VI.upper() + string.ascii_letters + string.digits + '#'))

# Zero denotes non-text. Letter labels combine case and Vietnamese tones.
SYMBOLS = r"@#$%&?!/\*()[]{}="
LABELS = ' ' + string.digits + string.ascii_lowercase + SYMBOLS


def label(c):
    base = unicodedata.normalize('NFD', c.lower().replace('đ','d'))[0]
    return LABELS.index(base)


def main():
    torch.manual_seed(741)
    torch.set_num_threads(4)
    rng=np.random.default_rng(741)
    inputs=[]
    labels=[]
    def sample(font,code,label):
        canvas=Image.new("L",(64,64))
        ImageDraw.Draw(canvas).text((32,32),code,font=font,anchor="mm",fill=255)
        glyph=np.asarray(canvas)>rng.integers(75,161)
        y,x=np.nonzero(glyph)
        if len(x)<8:return
        w,h=x.max()-x.min()+1,y.max()-y.min()+1
        if h<6 or w<2 or w>h*2:return
        a=np.arange(16)*2+1
        mask=glyph[y.min()+(a*h//32)[:,None],x.min()+a*w//32]
        inputs.append([*mask.flatten(),w/h])
        labels.append(label)
    for name in 'arial arialbd tahoma tahomabd segoeui segoeuib seguisb calibri calibrib verdana verdanab consola consolab times timesbd cour courbd'.split():
        for size in range(14,35,2):
            font=ImageFont.truetype(name+'.ttf',size)
            for c in VI + 3*string.digits + 2*SYMBOLS + string.ascii_letters:
                sample(font,c,label(c))
            for c in '<>+−×•○●→←↑↓⋮…●◦✓★◇□⊕':
                sample(font,c,0)
    for fontname in ['segmdl2','SegoeIcons','seguisym']:
        for size in (14,19,24,29):
            font=ImageFont.truetype(fontname+'.ttf',size)
            start=0x2190 if fontname=='seguisym' else 0xe700
            for i in rng.integers(start,start+2100,3250):
                sample(font,chr(i),0)
    x=torch.tensor(np.array(inputs,dtype='float32'))
    y=torch.tensor(labels,dtype=torch.long)
    net=nn.Sequential(nn.Linear(257,128),nn.ReLU(),nn.Linear(128,64),nn.ReLU(),nn.Linear(64,len(LABELS)))
    opt=torch.optim.AdamW(net.parameters(),lr=.003)
    loss_fn=nn.CrossEntropyLoss()
    for _ in range(32):
        for ids in torch.randperm(len(y)).split(256):
            loss=loss_fn(net(x[ids]),y[ids])
            opt.zero_grad()
            loss.backward()
            opt.step()
    print(len(LABELS),len(y),loss.item())
    with Path('solo.bin').open('wb') as f:
        for p in net.parameters():
            f.write(p.detach().numpy().astype('<f4').tobytes())

if __name__=='__main__':
    main()
