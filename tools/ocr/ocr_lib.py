import sys, os, io, json
from PIL import Image, ImageOps, ImageEnhance
from winocr import recognize_pil_sync as recognize_pil

def score(text):
    toks = [t for t in text.replace("\n", " ").split() if len(t) >= 2]
    alnum = sum(1 for t in toks if any(c.isalnum() for c in t))
    return alnum * 2 + sum(len(t) for t in toks) * 0.1

def prep(img, maxdim=2800, rotate=0, contrast=1.6):
    im = img.copy()
    if rotate:
        im = im.rotate(-rotate, expand=True)
    w, h = im.size
    s = maxdim / max(w, h)
    if s < 1:
        im = im.resize((int(w*s), int(h*s)), Image.LANCZOS)
    im = im.convert("L")
    im = ImageEnhance.Contrast(im).enhance(contrast)
    return im.convert("RGB")

def ocr_file(path):
    img = Image.open(path)
    img = ImageOps.exif_transpose(img)
    best = ("", -1, 0)
    for rot in (0, 90, 270, 180):
        im = prep(img, rotate=rot)
        try:
            r = recognize_pil(im, "es-MX")
            txt = r["text"]
        except Exception as e:
            txt = ""
        sc = score(txt)
        if sc > best[1]:
            best = (txt, sc, rot)
    return best

if __name__ == "__main__":
    p = sys.argv[1]
    txt, sc, rot = ocr_file(p)
    print(f"score={sc} rot={rot}")
    print("-----")
    print(txt[:3000])

