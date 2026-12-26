import { listen } from '@tauri-apps/api/event';

const hud = document.querySelector('#hud');
let clearTimer;

listen('input-event', ({ payload }) => {
  const label = String(payload || '').trim();
  if (!label) return;
  hud.replaceChildren();
  const key = document.createElement('span');
  key.className = 'key';
  key.textContent = label;
  hud.append(key);
  clearTimeout(clearTimer);
  clearTimer = setTimeout(() => {
    hud.innerHTML = '<span class="hint">等待键盘或鼠标操作</span>';
  }, 900);
});
