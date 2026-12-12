import os
from PIL import Image, ImageOps, ImageEnhance

SRC = r"D:\OpenCodeProyects\ECCSAProyects\Hussmann EtiquetaUnibody\documentacion-excel-imagenes"
DST = os.path.join(SRC, "opt")
os.makedirs(DST, exist_ok=True)

MAXDIM = 1800
for name in sorted(os.listdir(SRC)):
    if not name.lower().endswith(".jpeg"):
        continue
    p = os.path.join(SRC, name)
    im = ImageOps.exif_transpose(Image.open(p)).convert("RGB")
    w, h = im.size
    s = MAXDIM / max(w, h)
    if s < 1:
        im = im.resize((int(w * s), int(h * s)), Image.LANCZOS)
    im = ImageEnhance.Contrast(im).enhance(1.25)
    out = os.path.join(DST, name)
    im.save(out, "JPEG", quality=88, optimize=True)
print("done", len(os.listdir(DST)))
