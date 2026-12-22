// The outline's own shapes, grouped so that they press and tilt as ease.js says. The outline
// draws no shoulder buttons, and none are added: L1, L2, R1 and R2 are not shown.
import { pose } from './ease.js';

const NS = 'http://www.w3.org/2000/svg';
const make = (name, attrs = {}) => {
  const node = document.createElementNS(NS, name);
  for (const [k, v] of Object.entries(attrs)) node.setAttribute(k, v);
  return node;
};
const lit = (name, attrs) => make(name, { ...attrs, class: 'tour-lit' });

// Wraps `nodes`, which stand side by side, in one group.
function group(nodes, attrs) {
  const g = make('g', attrs);
  nodes[0].before(g);
  g.append(...nodes);
  return g;
}

const ROUND = { x: [426, 470], y: [377, 519], a: [475, 519], b: [426, 568] };
const SMALL = { select: [223, 622], start: [315, 622] };
const ARMS = { up: [0, -1, -19, -62], down: [0, 1, -19, 24], left: [-1, 0, -62, -19], right: [1, 0, 24, -19] };

// Returns a function that poses the controls at `t` seconds of the loop, or at rest for null.
export function controls(svg) {
  const parts = {};
  // A mark shows as strongly as its control is pushed.
  const show = (mark, v) => { mark.style.display = v ? '' : 'none'; mark.style.opacity = v; };
  // A press: `mark` shows and `body` sinks.
  const button = (key, body, mark, dx, dy) => {
    parts[key] = v => {
      body.setAttribute('transform', v ? `translate(${dx * v},${dy * v})` : '');
      show(mark, v);
    };
  };
  const at = (href, [x, y]) => svg.querySelector(`use[href="#${href}"][x="${x}"][y="${y}"]`);
  for (const [keys, href, r] of [[ROUND, 'btn', 18], [SMALL, 'small', 17]]) {
    for (const [key, place] of Object.entries(keys)) {
      const use = at(href, place), glyph = href === 'btn' ? use.nextElementSibling : null;
      const mark = lit('circle', { cx: place[0] - 1, cy: place[1] - 1, r });
      use.after(mark);
      button(key, group([use, mark, glyph].filter(Boolean)), mark, 3, 3);
    }
  }
  // The D-pad: the face of the cross leans toward the arm pressed.
  const pad = svg.querySelector('g[transform="translate(112,518)"]');
  const face = group([...pad.children].slice(2));
  const arms = Object.entries(ARMS).map(([key, [dx, dy, x, y]]) => {
    const mark = lit('rect', { x, y, width: 38, height: 38, rx: 7 });
    face.children[0].after(mark);
    return { key, dx, dy, mark };
  });
  // The sticks: the well stays, the cap goes over.
  const def = svg.querySelector('#stick');
  const caps = {};
  for (const [side, x] of [['ls', 101], ['rs', 437]]) {
    const use = at('stick', [x, 676]), whole = make('g', { transform: `translate(${x},676)` });
    const cap = make('g'), mark = lit('circle', { cx: 2, cy: 2, r: 23 });
    [...def.children].forEach((child, i) => (i < 2 ? whole : cap).append(child.cloneNode(true)));
    cap.append(mark);
    whole.append(cap);
    use.replaceWith(whole);
    caps[side] = { cap, mark };
  }

  let posed = null;
  return t => {
    const { depth, sticks } = pose(t);
    // Nothing is written while the controls are where they were.
    const now = JSON.stringify([depth, sticks], (_, v) => (typeof v === 'number' ? Math.round(v * 500) / 500 : v));
    if (now === posed) return;
    posed = now;
    for (const [key, set] of Object.entries(parts)) set(depth[key] || 0);
    let x = 0, y = 0;
    for (const { key, dx, dy, mark } of arms) {
      const v = depth[key] || 0;
      x += dx * v * 5;
      y += dy * v * 5;
      show(mark, v);
    }
    face.setAttribute('transform', `translate(${x},${y})`);
    for (const [side, { cap, mark }] of Object.entries(caps)) {
      cap.setAttribute('transform', `translate(${sticks[side] * 17},0)`);
      show(mark, Math.abs(sticks[side]));
    }
  };
}
