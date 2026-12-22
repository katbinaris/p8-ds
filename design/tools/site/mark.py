"""The "P8" mark: the P and the 8 of the boot title, from the same points and lean as
crates/deck-ui/src/widgets/boot_fx.rs, cream above and salmon below on a dark tile."""

P = [[(0, 0), (15, 0), (20, 4), (20, 15), (15, 19), (8, 19), (8, 30), (0, 30)],
     [(8, 6), (12, 6), (13, 8), (13, 11), (12, 13), (8, 13)]]
EIGHT = [[(4, 0), (17, 0), (21, 4), (21, 11), (18, 15), (21, 19), (21, 26), (17, 30), (4, 30), (0, 26),
          (0, 19), (3, 15), (0, 11), (0, 4)],
         [(8, 6), (13, 6), (13, 12), (8, 12)],
         [(8, 18), (13, 18), (13, 24), (8, 24)]]
LEAN, SPACE, HIGH, SIDE = 0.16, 2.5, 30, 54

def svg():
    wide = 20 + SPACE + 21 + HIGH * LEAN
    left, top = (SIDE - wide) / 2, (SIDE - HIGH) / 2
    path = ""
    for start, letter in ((0, P), (20 + SPACE, EIGHT)):
        for contour in letter:
            points = [f"{left + start + x + (HIGH - y) * LEAN:.2f} {top + y:g}" for x, y in contour]
            path += "M" + "L".join(points) + "Z"
    return (f'<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 {SIDE} {SIDE}" aria-hidden="true">'
            f'<linearGradient id="p8" gradientUnits="userSpaceOnUse" x1="0" y1="{top:g}" x2="0" y2="{top + HIGH:g}">'
            '<stop offset=".42" stop-color="#efe4cb"/><stop offset=".42" stop-color="#e09a7c"/></linearGradient>'
            f'<rect width="{SIDE}" height="{SIDE}" rx="12" fill="#232323"/>'
            f'<path fill="url(#p8)" fill-rule="evenodd" d="{path}"/></svg>')
