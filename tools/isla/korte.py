"""Bilog sa gitna ng basketball court -> assets/textures/korte_{c,n,orm}.jpg. Sariling disenyo: bola at araw, "Liga ng Kabataan"."""
import cairocffi as C, cv2, numpy as np, math, os
OUT = os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "..", "assets", "textures"); N, SS = 1024, 2; S = N * SS
s = C.ImageSurface(C.FORMAT_RGB24, S, S); c = C.Context(s); c.scale(S / 2, S / 2); c.translate(1, 1)
BU, PU, DI, W, K = (.04, .16, .48), (.74, .07, .10), (.98, .78, .12), (.95, .95, .92), (.05, .05, .07)
def bilog(r, col): c.new_path(); c.arc(0, 0, r, 0, 7); c.set_source_rgb(*col); c.fill()
c.set_source_rgb(*W); c.paint(); bilog(.985, BU); bilog(.955, W); bilog(.935, BU); bilog(.665, W)
# gitna: kalahating asul at pula na may sinag
c.save(); c.arc(0, 0, .645, 0, 7); c.clip(); c.set_source_rgb(*PU); c.paint()
for i in range(16): a = i * math.tau / 16; c.new_path(); c.move_to(0, 0); c.line_to(math.cos(a - .10) * .7, math.sin(a - .10) * .7); c.line_to(math.cos(a + .10) * .7, math.sin(a + .10) * .7); c.close_path(); c.set_source_rgb(*(DI if i % 2 == 0 else (.86, .16, .14))); c.fill()
c.restore(); bilog(.43, W); bilog(.41, (.90, .42, .10))
# bola
c.save(); c.arc(0, 0, .41, 0, 7); c.clip(); c.set_source_rgb(*K); c.set_line_width(.020); c.rotate(-.35)
c.move_to(-.5, 0); c.line_to(.5, 0); c.stroke(); c.move_to(0, -.5); c.line_to(0, .5); c.stroke(); [(c.new_path(), c.arc(sg * .52, 0, .36, 0, 7), c.stroke()) for sg in (-1, 1)]; c.restore(); c.new_path(); c.arc(0, 0, .41, 0, 7); c.set_source_rgb(*K); c.set_line_width(.022); c.stroke()
def paikot(t, r, h, itaas=True, font="Alfa Slab One", col=W, gap=1.08):
    c.select_font_face(font); c.set_font_size(1.); H = c.text_extents("H")[3]; k = h / H; adv = [c.text_extents(q)[4] * k * gap for q in t]; L = sum(adv); a = -L / 2 / r
    for q, d in zip(t, adv):
        m = a + d / 2 / r; c.save(); c.rotate(m if itaas else -m); c.translate(0, -r if itaas else r); c.scale(k, k); w = c.text_extents(q)[4]; c.move_to(-w / 2, H / 2 if itaas else H / 2); c.set_source_rgb(*col); c.show_text(q); c.restore(); a += d / r
paikot("LIGA NG KABATAAN", .80, .135); paikot("BARANGAY SAN PEDRO", .80, .115, False, col=DI)
for sg in (-1, 1):
    c.new_path(); x = sg * .80; [c.line_to(x + math.sin(i * math.pi / 5) * .055 * (1 if i % 2 == 0 else .42), -.0 - math.cos(i * math.pi / 5) * .055 * (1 if i % 2 == 0 else .42)) for i in range(10)]; c.close_path(); c.set_source_rgb(*DI); c.fill()
a = cv2.resize(np.ndarray((S, S, 4), np.uint8, bytes(s.get_data()))[..., :3], (N, N), interpolation=cv2.INTER_AREA).astype(np.float32) / 255; r = np.random.default_rng(4)
def nz(k, o=5):
    q = np.zeros((N, N), np.float32); g = 1.
    for i in range(o): n = k * 2 ** i; q += g * cv2.resize(r.random((n, n), np.float32), (N, N), interpolation=cv2.INTER_CUBIC); g *= .6
    return cv2.normalize(q, None, 0, 1, cv2.NORM_MINMAX)
n1, n2 = nz(5), nz(30, 5); gas = np.clip((n1 * .5 + n2 * .7 - .74) * 5, 0, 1)[..., None]; a = a * (.86 + .22 * n1[..., None]) * (1 - gas * .75) + np.array([.42, .46, .48], np.float32) * gas * .75   # gasgas ng sapatos
cv2.imwrite(OUT + "/korte_c.jpg", (a * 255).clip(0, 255).astype(np.uint8), [1, 91]); cv2.imwrite(OUT + "/korte_n.jpg", np.full((64, 64, 3), (255, 128, 128), np.uint8)); cv2.imwrite(OUT + "/korte_orm.jpg", cv2.resize((np.dstack([np.zeros((N, N)), .38 + .4 * gas[..., 0], np.ones((N, N))]) * 255).astype(np.uint8), (512, 512)), [1, 88])
