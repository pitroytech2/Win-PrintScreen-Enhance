import string
from pathlib import Path
from PIL import Image,ImageDraw,ImageFont
import numpy as np
import torch
from torch import nn

# Include every Vietnamese vowel/tone combination in both cases.
VI = ('aáàảãạăắằẳẵặâấầẩẫậeéèẻẽẹêếềểễệiíìỉĩị'
      'oóòỏõọôốồổỗộơớờởỡợuúùủũụưứừửữựyýỳỷỹỵđ')
VI = ''.join(dict.fromkeys(VI + VI.upper() + string.ascii_letters + string.digits + '#'))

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
        if h<7 or w<3 or w>h*2:return
        a=np.arange(12)*2+1
        mask=glyph[y.min()+(a*h//24)[:,None],x.min()+a*w//24]
        inputs.append([*mask.flatten(),w/h])
        labels.append(label)
    for name in 'arial arialbd tahoma tahomabd segoeui segoeuib seguisb calibri calibrib verdana verdanab consola consolab times timesbd cour courbd'.split():
        for size in range(14,35,2):
            font=ImageFont.truetype(name+'.ttf',size)
            for c in VI:
                sample(font,c,1)
            for c in '<>+=×•○●→←↑↓⋮…●◦✓★◇□⊕':
                sample(font,c,0)
    for fontname in ['segmdl2','SegoeIcons','seguisym']:
        for size in (14,19,24,29):
            font=ImageFont.truetype(fontname+'.ttf',size)
            start=0x2190 if fontname=='seguisym' else 0xe700
            for i in rng.integers(start,start+2100,3250):
                sample(font,chr(i),0)
    x=torch.tensor(np.array(inputs,dtype='float32'))
    y=torch.tensor(labels,dtype=torch.float32)
    net=nn.Sequential(nn.Linear(145,96),nn.ReLU(),nn.Linear(96,32),nn.ReLU(),nn.Linear(32,1))
    opt=torch.optim.AdamW(net.parameters(),lr=.003)
    loss_fn=nn.BCEWithLogitsLoss()
    for _ in range(25):
        for ids in torch.randperm(len(y)).split(256):
            loss=loss_fn(net(x[ids]).flatten(),y[ids])
            opt.zero_grad()
            loss.backward()
            opt.step()
    print(len(y),loss.item())
    with Path('glyph.bin').open('wb') as f:
        for p in net.parameters():
            f.write(p.detach().numpy().astype('<f4').tobytes())

if __name__=='__main__':
    main()
