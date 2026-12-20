from PIL import ImageFont,Image,ImageDraw
import string
from pathlib import Path
def render():
    groups=['0123456789',string.ascii_letters,r'@#$%&?!/\*()[]{}=', 'ởổốềấặộđỗỹịữắợừậễẻựỵ','+→←↑↓×●○◆✓•□']
    with Path('solo-fixtures.dat').open('wb') as f:
        for name in ('cambria.ttc','segoeuil.ttf','bahnschrift.ttf'):
            for size in (17,23,29):
                font=ImageFont.truetype(name,size)
                symbols=ImageFont.truetype("seguisym.ttf",size)
                for bg,fg in [(25,235),(248,28)]:
                    for group,chars in enumerate(groups):
                        for c in chars:
                            img=Image.new('L',(48,48),bg)
                            ImageDraw.Draw(img).text((24,24),c,font=font if group!=4 else symbols,anchor='mm',fill=fg)
                            if img.getextrema()[0]==img.getextrema()[1]:continue
                            f.write(bytes([group,chars.index(c)]))
                            f.write(img.tobytes())
if __name__=='__main__':
    render()
