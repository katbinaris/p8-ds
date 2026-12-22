// Code blocks: the header, the copy button and a small syntax colouring for JSON and Rust.
import { el } from './base.js';


// Each pattern's groups name the colour of what they match; text between matches stays plain.
const SYNTAX = {
  json: [['key', /"(?:\\.|[^"\\])*"(?=\s*:)/], ['str', /"(?:\\.|[^"\\])*"/], ['num', /-?\b\d+(?:\.\d+)?\b|\b(?:true|false|null)\b/]],
  rust: [['com', /\/\/.*|#!?\[[^\]\n]*\]/], ['str', /"(?:\\[\s\S]|[^"\\])*"|'(?:\\.|[^'\\\n])'/],
    ['key', /\b(?:as|break|const|continue|crate|else|enum|false|fn|for|if|impl|in|let|loop|match|mod|move|mut|pub|ref|return|Self|self|static|struct|super|trait|true|type|unsafe|use|where|while)\b/],
    ['num', /\b\d[\d_]*(?:\.\d+)?(?:[iuf](?:8|16|32|64|size))?\b|\b[A-Z][A-Za-z0-9_]*\b/],
    ['fn', /\b[a-z_][a-z0-9_]*!?(?=\()/]],
};

function coloured(text, lang) {
  const rules = SYNTAX[lang], out = [];
  const pattern = new RegExp(rules.map(([, p]) => `(${p.source})`).join('|'), 'g');
  let from = 0;
  for (const found of text.matchAll(pattern)) {
    const [kind] = rules[found.slice(1).findIndex(g => g !== undefined)];
    out.push(text.slice(from, found.index), el('span', { class: 't-' + kind }, found[0]));
    from = found.index + found[0].length;
  }
  out.push(text.slice(from));
  return out;
}

// JSON with what fits on one line kept there.
export function pretty(value, indent = '', lead = 0) {
  const line = JSON.stringify(value);
  if (value === null || typeof value !== 'object') return line;
  const spaced = line.replace(/("(?:\\.|[^"\\])*")|([:,])/g, (m, str, mark) => str || mark + ' ');
  if (indent.length + lead + spaced.length <= 88) return spaced;
  const inner = indent + '  ', list = Array.isArray(value);
  const items = Object.entries(value).map(([k, v]) => {
    const key = list ? '' : JSON.stringify(k) + ': ';
    return inner + key + pretty(v, inner, key.length);
  });
  return `${list ? '[' : '{'}\n${items.join(',\n')}\n${indent}${list ? ']' : '}'}`;
}

async function copyText(text) {
  try { await navigator.clipboard.writeText(text); return true; } catch { /* refused: copy by selection */ }
  const area = el('textarea', { value: text });
  document.body.append(area);
  area.select();
  const done = document.execCommand('copy');
  area.remove();
  return done;
}

export function codeBlock(name, text, lang) {
  const button = el('button', { 'aria-label': `Copy ${name}`, onclick: async () => {
    button.textContent = await copyText(text) ? 'Copied' : 'Not copied';
    setTimeout(() => { button.textContent = 'Copy'; }, 1500);
  } }, 'Copy');
  return el('figure', { class: 'code' }, el('figcaption', {}, el('code', {}, name), button),
    el('pre', { tabindex: '0' }, el('code', {}, coloured(text, lang))));
}
