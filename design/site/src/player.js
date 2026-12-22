// Shows the assembly's 640 x 480 picture at any width with even pixels. At a whole multiple of
// 640 display pixels it is enlarged with hard edges. At any other width it is first enlarged by a
// whole number, to at least the size on the display, then reduced smoothly to exactly that size.
const big = document.createElement('canvas');
// The player's width in display pixels. Before it is on the page it has none.
const wide = canvas => Math.round(canvas.getBoundingClientRect().width * devicePixelRatio) || 640;

export const sizeKey = wide;

export function present(canvas, source) {
  const w = wide(canvas), h = Math.round(w * 3 / 4);
  if (canvas.width !== w || canvas.height !== h) Object.assign(canvas, { width: w, height: h });
  const exact = w % source.width === 0;
  canvas.style.imageRendering = exact ? '' : 'auto';
  let from = source;
  if (!exact && w > source.width) {
    const times = Math.ceil(w / source.width);
    if (big.width !== source.width * times) Object.assign(big, { width: source.width * times, height: source.height * times });
    const b = big.getContext('2d');
    b.imageSmoothingEnabled = false;
    b.drawImage(source, 0, 0, big.width, big.height);
    from = big;
  }
  const g = canvas.getContext('2d');
  g.imageSmoothingEnabled = !exact;
  g.drawImage(from, 0, 0, w, h);
}
