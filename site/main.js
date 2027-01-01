// Mga lugar ng Invasion sa mapa, sa metro mula sa gitna ng 2 km na isla (galing sa assets/maps/isla.json).
const PLACES = [["A", 640, 330], ["B", 290, 690], ["C", 70, 150], ["D", -430, 610], ["E", 610, -120], ["F", 430, -430], ["G", 90, -560], ["H", -90, -210], ["I", -478, -402], ["J", -640, 20]];
const map = document.getElementById("map");
const buttons = [...document.querySelectorAll("#stops button")];
const at = (v) => (v + 1000) / 20;
const pins = PLACES.map(([name, x, z]) => {
  const p = document.createElement("span");
  p.className = "pin";
  p.textContent = name;
  p.setAttribute("aria-hidden", "true");
  p.style.left = at(x) + "%";
  p.style.top = at(z) + "%";
  map.append(p);
  return p;
});
function go(n) {
  buttons.forEach((b, i) => b.setAttribute("aria-pressed", i === n));
  pins.forEach((p, i) => (p.className = "pin " + ["ours", "live", "theirs"][Math.sign((i >> 1) - n) + 1]));
  // ilapit ang mapa sa dalawang lugar, nang hindi lumalampas sa gilid
  const [a, b] = [PLACES[n * 2], PLACES[n * 2 + 1]];
  const k = Math.min(1.6, 1100 / Math.max(Math.abs(a[1] - b[1]), Math.abs(a[2] - b[2]), 1));
  const move = (i) => Math.min(0, Math.max(100 - 100 * k, 50 - (k * (at(a[i]) + at(b[i]))) / 2));
  map.style.transform = `translate(${move(1)}%, ${move(2)}%) scale(${k})`;
  map.style.setProperty("--k", 1 / k);
}
buttons.forEach((b, i) => b.addEventListener("click", () => go(i)));
go(0);

// Linux: unahin ang para sa kanila
if (/Linux/.test(navigator.userAgent) && !/Android/.test(navigator.userAgent)) {
  for (const g of document.querySelectorAll(".get")) {
    const [w, l] = g.children;
    w.classList.add("alt");
    l.classList.remove("alt");
    g.prepend(l);
  }
}
