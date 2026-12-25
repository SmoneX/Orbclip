import { mount } from 'svelte';
import './app.css';
import App from './App.svelte';

/** Chromium paints its own "返回 / 刷新 / 另存为" menu on right-click. In a
 *  transparent floating widget that menu is pure noise: every right-click is
 *  either the orb's own menu or a miss. Text fields keep theirs so IME and
 *  clipboard shortcuts still work. */
document.addEventListener('contextmenu', (e) => {
  const el = e.target as HTMLElement | null;
  const tag = el?.tagName;
  if (tag === 'INPUT' || tag === 'TEXTAREA') return;
  e.preventDefault();
});

const target = document.getElementById('app');
if (!target) throw new Error('#app mount point missing');

export default mount(App, { target });
