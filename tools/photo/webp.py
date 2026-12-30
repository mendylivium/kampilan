"""Pinapaliit ang mabibigat na texture na may alpha: PNG papuntang WebP (54 MB -> 7 MB). Takbo pagkatapos gawin muli ang alinman sa mga ito.
python3 tools/photo/webp.py"""
from PIL import Image; import glob, os
T = os.path.join(os.path.dirname(__file__), "..", "..", "assets", "textures", "")
for f in sorted(glob.glob(T + "*_hair.png")) + [T + x + ".png" for x in ("foliage", "signs", "billboard", "mapa", "damo")]:
    if os.path.exists(f): Image.open(f).save(f[:-4] + ".webp", "WEBP", quality=94 if os.path.basename(f)[:-4] in ("signs", "mapa", "billboard") else 90, method=6, alpha_quality=100, exact=True); os.remove(f)
