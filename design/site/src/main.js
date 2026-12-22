// The order of the styles is the cascade: later files override earlier ones.
import { inject } from '@vercel/analytics';
import './style.css';
import './controls.css';
import './pages.css';
import './start.css';
import './code.css';
import './narrow.css';
import './home.css';
import './tour/tour.css';
// The router: draws the first page.
import './shell.js';

inject();
