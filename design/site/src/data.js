// The exported data (design/tools/site.py) and the token table the drawings read.
import SITE from '../data/site.json';
import { T } from '../../renderers/web/tokens.js';

Object.assign(T, SITE.tokens);

export { SITE, T };
