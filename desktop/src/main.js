import { listen } from '@tauri-apps/api/event';

const hud = document.querySelector('#hud');
const active = new Set();
let clearTimer;

function displayName(raw) {
  const aliases = {
    ControlLeft: 'Ctrl', ControlRight: 'Ctrl',
    ShiftLeft: 'Shift', ShiftRight: 'Shift',
    Alt: 'Alt', AltGr: 'Alt',
    MetaLeft: 'Win', MetaRight: 'Win',
    Left: '鼠标左键', Right: '鼠标右键', Middle: '鼠标中键',
    Unknown: '按键'
  };
  if (aliases[raw]) return aliases[raw];
  return raw.replace(/^Key/, '').replace(/^Digit/, '').replace(/^Num/, 'Num ');
}

function render(extra = []) {
  hud.replaceChildren();
  const labels = [...active, ...extra];
  if (!labels.length) {
    const hint = document.createElement('span');
    hint.className = 'hint';
    hint.textContent = '等待键盘或鼠标操作';
    hud.append(hint);
    return;
  }
  for (const label of labels) {
    const key = document.createElement('span');
    key.className = 'key';
    key.textContent = displayName(label);
    hud.append(key);
  }
}

listen('input-event', ({ payload }) => {
  if (!payload || typeof payload.label !== 'string') return;
  const { label, pressed, transient } = payload;
  if (transient) {
    render([label]);
    clearTimeout(clearTimer);
    clearTimer = setTimeout(() => render(), 500);
    return;
  }
  if (pressed) active.add(label);
  else active.delete(label);
  clearTimeout(clearTimer);
  render();
});
