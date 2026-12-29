import { computed, ref, reactive, watch, nextTick } from 'vue';
import { invoke, isTauri } from '@tauri-apps/api/core';
import { getCurrentWindow } from '@tauri-apps/api/window';

export type Todo = {
  fileIds?: string[];
  noteId?: string;
  time?: string;
  end?: string;
  id: string;
  name: string;
  note: string;
  pid: string;
  due: string;
  done: string;
  star: boolean;
};
export type Note = { id: string; name: string; body: string; star: boolean; updated: number };
export type Doc = {
  managed?: boolean;
  id: string;
  pid: string;
  name: string;
  path: string;
  relative: string;
  size: number;
  updated: number;
  kind: string;
};
// The legacy payload is carried through unchanged so users can reopen it in 0.3.
type Workspace = {
  templates: unknown[];
  version: 1;
  projects: unknown[];
  todos: Todo[];
  notes: Note[];
  files: Doc[];
  dark: boolean;
  accent: string;
  themeVersion?: number;
};
export const desktop = isTauri(),
  win = desktop ? getCurrentWindow() : null;
export const uid = () => crypto.randomUUID();
export const day = (d = new Date()) =>
  [d.getFullYear(), String(d.getMonth() + 1).padStart(2, '0'), String(d.getDate()).padStart(2, '0')].join(
    '-',
  );
export function shift(s: string, n: number) {
  const d = new Date(s + 'T12:00');
  d.setDate(d.getDate() + n);
  return day(d);
}
export const now = ref(Date.now());
export const today = computed(() => day(new Date(now.value)));
function refresh() {
  now.value = Date.now();
}
setInterval(refresh, 15000);
window.addEventListener('focus', refresh);
document.addEventListener('visibilitychange', refresh);
export const weekday = (s: string) => '周' + '日一二三四五六'[new Date(s + 'T12:00').getDay()];
export const dateLabel = (s: string) =>
  s ? (s.slice(0, 4) === today.value.slice(0, 4) ? '' : s.slice(0, 4) + '年') + short(s) : '未安排';
export const monday = (s: string) => shift(s, -((new Date(s + 'T12:00').getDay() + 6) % 7));
export const short = (s: string) =>
  s ? Number(s.slice(5, 7)) + '月' + Number(s.slice(-2)) + '日' : '未设置';
export const contains = (s: string, q: string) => s.toLowerCase().includes(q.trim().toLowerCase());
export const db = reactive<Workspace>({
  version: 1,
  projects: [],
  templates: [],
  todos: [],
  notes: [],
  files: [],
  dark: false,
  accent: '#08796d',
});
export const ui = reactive({
  page: '工作台',
  root: '',
  landing: '',

  modal: '',
  toast: '',
  error: '',
  busy: false,
  ready: false,
  collapsed: false,
  calendar: false,
  slot: undefined as { x: number; y: number; date: string; start: number; end: number } | undefined,
  date: today.value,
});
export const library = computed(() => db.files.filter((f) => !f.pid).sort((a, b) => b.updated - a.updated));
export const filesFor = (t: Todo) => library.value.filter((f) => t.fileIds?.includes(f.id));
const taskIndex = computed(() => {
  const index = new Map<string, Todo[]>();
  for (const t of db.todos)
    for (const id of t.fileIds || []) {
      if (!index.has(id)) index.set(id, []);
      index.get(id)!.push(t);
    }
  return index;
});
export const tasksFor = (f: Doc) => taskIndex.value.get(f.id) || [];
export const sourceFor = (t: Todo) => db.notes.find((n) => n.id === t.noteId);
export const dueTime = (t: Todo) => t.end || t.time || '';
export const timeLabel = (t: Todo) =>
  t.time && t.end ? t.time + ' – ' + t.end : dueTime(t) ? dueTime(t) + ' 截止' : t.due ? '全天' : '未安排';
export const dueStamp = (t: Todo) =>
  t.due ? new Date(t.due + 'T' + (dueTime(t) || '23:59:59.999')).getTime() : Infinity;
export function deadline(t: Todo) {
  const ms = dueStamp(t) - now.value;
  if (t.done) return { kind: 3, text: '已完成' };
  if (!Number.isFinite(ms) || ms > 86400000) return { kind: 1, text: '' };
  if (ms <= 0) return { kind: 0, text: '已逾期' };
  const min = Math.ceil(ms / 60000);
  return {
    kind: 2,
    text:
      '剩 ' +
      (min < 60
        ? min + ' 分钟'
        : Math.floor(min / 60) + ' 小时' + (min % 60 ? ' ' + (min % 60) + ' 分钟' : '')),
    urgent: min <= 60,
  };
}
export const attention = computed(() => db.todos.filter((t) => [0, 2].includes(deadline(t).kind)));
export function byDeadline(a: Todo, b: Todo) {
  return Number(!!a.done) - Number(!!b.done) || dueStamp(a) - dueStamp(b) || Number(b.star) - Number(a.star);
}
let revision = 0,
  timer = 0;
export function toast(s: string) {
  undone.value = undefined;
  ui.toast = s;
  clearTimeout(timer);
  timer = window.setTimeout(() => (ui.toast = ''), 3600);
}
export async function run<T>(work: () => Promise<T>) {
  try {
    return await work();
  } catch (e) {
    toast(String(e));
  }
}
let saving = Promise.resolve();
const key = 'anxur-v1';
let canClose = () => true;
export async function init(guard = () => true) {
  canClose = guard;
  try {
    const source: { body: string; revision: number; root?: string; imported?: boolean; missing?: number } =
      desktop
        ? await invoke<{ body: string; revision: number }>('load')
        : { body: localStorage.getItem(key) || 'null', revision: 0 };
    revision = source.revision;
    const data = JSON.parse(source.body);
    if (
      data &&
      (data.version !== 1 || !['projects', 'todos', 'files', 'notes'].every((k) => Array.isArray(data[k])))
    )
      throw Error('无法读取此版本的数据');
    if (data) Object.assign(db, data);
    if (db.accent === '#545ed8' && !data?.themeVersion) db.accent = '#08796d';
    ui.root = source.root || '';
    if (source.imported)
      toast(
        source.missing
          ? '已迁移工作区，' + source.missing + ' 份资料缺失，保留原路径'
          : '已将旧版工作区复制到程序目录',
      );
    db.themeVersion = 1;
    ui.ready = true;
    watch(db, () => {
      const body = JSON.stringify(db);
      saving = saving
        .then(async () => {
          if (ui.error) return;
          if (desktop) revision = await invoke<number>('save', { revision, body });
          else localStorage.setItem(key, body);
        })
        .catch((e) => {
          ui.error = '保存失败。' + String(e);
        });
    });
    await win?.onCloseRequested(async (e) => {
      e.preventDefault();
      await closeApp();
    });
  } catch (e) {
    ui.error = '打开工作区失败。' + String(e);
  }
}
export async function closeApp() {
  if (!canClose()) return;
  await nextTick();
  await saving;
  if (ui.error && ui.ready && ui.modal !== '关闭确认') {
    ui.modal = '关闭确认';
    return;
  }
  await win?.destroy();
}
export function openStorage(folder: 'data' | 'library' | '' = '') {
  if (desktop) return run(() => invoke('open_storage', { folder }));
}
export function nav(page: string) {
  ui.modal = '';
  ui.page = page;
}
export function showTasks(calendar: boolean, date = today.value) {
  ui.calendar = calendar;
  ui.landing = calendar ? '' : date;
  ui.date = date;
  nav('待办');
}
export function remove<T extends { id: string }>(list: T[], v: T) {
  const i = list.findIndex((x) => x.id === v.id);
  if (i >= 0) list.splice(i, 1);
}
export const task = ref<Todo>(),
  note = ref<Note>(),
  doc = ref<Doc>(),
  selectedTasks = ref<string[]>([]);
export const newTask = (due = today.value): Todo => ({
  id: '',
  name: '',
  note: '',
  due,
  pid: '',
  time: '',
  end: '',
  done: '',
  star: false,
  fileIds: [],
});
export function editTask(t?: Todo, initial: Partial<Todo> = {}) {
  const data = t || { ...newTask(), ...initial };
  task.value = { ...data, fileIds: [...(data.fileIds || [])] };
  if (data.time && !data.end) {
    task.value.end = data.time;
    task.value.time = '';
  }
  ui.modal = '待办';
}
export function addTask(name: string, due: string) {
  db.todos.unshift({ ...newTask(due), name: name.trim(), id: uid() });
}
export function saveTask() {
  const t = task.value!;
  t.name = t.name.trim();
  if (t.id) Object.assign(db.todos.find((v) => v.id === t.id)!, t);
  else db.todos.unshift({ ...t, id: uid() });
  if (ui.page === '待办' && t.due) ui.date = t.due;
  ui.modal = '';
  toast(t.id ? '已保存待办' : '已创建待办');
}
export function saveLinks() {
  const id = doc.value!.id;
  const selected = new Set(selectedTasks.value);
  for (const t of db.todos) {
    if (selected.has(t.id)) {
      if (!t.fileIds?.includes(id)) t.fileIds = [...(t.fileIds || []), id];
    } else if (t.fileIds?.includes(id)) t.fileIds = t.fileIds.filter((f) => f !== id);
  }
  ui.modal = '';
  toast('已保存资料关联');
}
type Undo = { id: string; before: Partial<Todo> };
export const undone = ref<Undo>();
export function reschedule(t: Todo, date: string) {
  if (t.due === date) return;
  toast(date ? '已改至' + dateLabel(date) : '已移到未安排');
  undone.value = { id: t.id, before: { due: t.due, time: t.time, end: t.end } };
  t.due = date;
  if (!date) {
    t.time = '';
    t.end = '';
  }
}
export function toggle(t: Todo) {
  if (db.todos.includes(t)) {
    toast(t.done ? '已恢复待办' : '待办已完成');
    undone.value = { id: t.id, before: { done: t.done } };
  }
  t.done = t.done ? '' : today.value;
}
export function undo() {
  const item = db.todos.find((t) => t.id === undone.value?.id);
  if (item && undone.value) Object.assign(item, undone.value.before);
  ui.toast = '';
  undone.value = undefined;
}
export function editNote(n?: Note) {
  note.value = n ? { ...n } : { id: '', name: '', body: '', star: false, updated: 0 };
  ui.modal = '随手记';
}
export function saveNote() {
  const n = note.value!;
  if (!(n.name.trim() || n.body.trim())) return toast('请输入标题或正文');
  n.name = n.name.trim() || n.body.split('\n')[0].slice(0, 32) || '无标题';
  n.updated = Date.now();
  if (n.id) Object.assign(db.notes.find((v) => v.id === n.id)!, n);
  else db.notes.unshift({ ...n, id: uid() });
  ui.modal = '';
}
export function taskFromNote(n: Note) {
  editTask(undefined, { name: n.name, note: n.body, noteId: n.id });
}
export async function flush() {
  await nextTick();
  await saving;
  if (ui.error) throw Error(ui.error);
}
export async function output(name: string, body: string) {
  if (desktop) {
    if (await run(() => invoke('export_text', { name, body }))) toast('已导出 ' + name);
    return;
  }
  const a = document.createElement('a');
  a.href = URL.createObjectURL(new Blob([body]));
  a.download = name;
  a.click();
  setTimeout(() => URL.revokeObjectURL(a.href), 5000);
}
