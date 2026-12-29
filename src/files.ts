import { ref } from 'vue';
import { invoke } from '@tauri-apps/api/core';
import { listen } from '@tauri-apps/api/event';
import {
  db,
  desktop,
  doc,
  flush,
  run,
  selectedTasks,
  task,
  tasksFor,
  toast,
  ui,
  uid,
  type Doc,
} from './store';

type Copy = Pick<Doc, 'path' | 'name' | 'size' | 'updated' | 'managed'>;
type Batch = { items: Copy[]; failures: string[] };
export const preview = ref(''),
  picture = ref('');
export function bytes(n: number) {
  if (n < 1024) return n + ' B';
  if (n < 1048576) return (n / 1024).toFixed(1) + ' KB';
  return (n / 1048576).toFixed(1) + ' MB';
}

// Only the web preview uses IndexedDB. The desktop library always uses ordinary files.
async function browserFile(id: string, file?: File) {
  const storage = await new Promise<IDBDatabase>((resolve, reject) => {
    const r = indexedDB.open('anxur-library', 1);
    r.onupgradeneeded = () => r.result.createObjectStore('files');
    r.onsuccess = () => resolve(r.result);
    r.onerror = () => reject(r.error);
  });
  try {
    return await new Promise<File>((resolve, reject) => {
      const tx = storage.transaction('files', file ? 'readwrite' : 'readonly');
      const store = tx.objectStore('files');
      const get = file ? null : store.get(id);
      if (file) store.put(file, id);
      tx.oncomplete = () =>
        file || get?.result ? resolve(file || get!.result) : reject(Error('文件不存在'));
      tx.onabort = () => reject(tx.error);
    });
  } finally {
    storage.close();
  }
}
async function chooseWeb() {
  const input = document.createElement('input');
  input.type = 'file';
  input.multiple = true;
  const files = await new Promise<File[]>((resolve) => {
    input.onchange = () => resolve(Array.from(input.files || []));
    input.oncancel = () => resolve([]);
    input.click();
  });
  return files;
}
async function webUpload(dropped?: File[]): Promise<Batch> {
  const files = dropped || (await chooseWeb());
  const items: Copy[] = [],
    failures: string[] = [];
  for (const file of files) {
    const path = uid();
    try {
      await browserFile(path, file);
      items.push({ path, name: file.name, managed: true, size: file.size, updated: Date.now() });
    } catch (e) {
      failures.push(file.name + ' ' + e);
    }
  }
  return { items, failures };
}
export const dropping = ref(false);
export function watchDrops(canDrop: () => boolean) {
  function handle(phase: string, files?: File[]) {
    const active = canDrop() && !ui.busy && !ui.error;
    dropping.value = !!active && phase === 'enter';
    if (active && phase === 'drop') void upload(ui.modal === '待办', true, files);
  }
  if (desktop) {
    void run(() => listen<string>('library-drag', (event) => handle(event.payload)));
    return;
  }
  window.addEventListener('dragover', (e) => {
    if (e.dataTransfer?.types.includes('Files')) {
      e.preventDefault();
      handle('enter');
    }
  });
  window.addEventListener('dragleave', (e) => {
    if (!e.relatedTarget) handle('leave');
  });
  window.addEventListener('drop', (e) => {
    e.preventDefault();
    const files = Array.from(e.dataTransfer?.files || []);
    handle(files.length ? 'drop' : 'leave', files);
  });
}
export async function upload(link = false, dropped = false, files?: File[]) {
  if (ui.busy || ui.error) return;
  ui.busy = true;
  const target = link ? task.value : null;
  try {
    const res = desktop ? await invoke<Batch | null>('upload', { dropped }) : await webUpload(files);
    if (!res) return;
    const added = res.items.map((f) => ({ ...f, id: uid(), pid: '', relative: f.name, kind: '其他资料' }));
    if (added.length) {
      db.files.unshift(...added);
      if (target) target.fileIds = [...(target.fileIds || []), ...added.map((f) => f.id)];
      await flush();
    }
    if (added.length || res.failures.length)
      toast(
        '已入库 ' +
          added.length +
          ' 份' +
          (res.failures.length ? '，失败 ' + res.failures.length + ' 份 · ' + res.failures[0] : ''),
      );
  } catch (e) {
    toast('上传失败 · ' + e);
  } finally {
    ui.busy = false;
  }
}
export async function convert(f: Doc) {
  if (ui.busy || f.managed || !desktop) return;
  ui.busy = true;
  try {
    const info = await invoke<Copy>('import_reference', { path: f.path });
    Object.assign(f, info);
    await flush();
    toast('已保存独立副本，原文件保持不变');
  } catch (e) {
    toast(String(e));
  } finally {
    ui.busy = false;
  }
}
export const reveal = (f: Doc) =>
  run(async () => {
    await flush();
    await invoke('reveal', { path: f.path });
  });
export const openFile = (f: Doc) =>
  run(async () => {
    await flush();
    if (desktop) return invoke('open_document', { path: f.path });
    const a = document.createElement('a');
    a.href = URL.createObjectURL(await browserFile(f.path));
    a.download = f.name;
    a.click();
    setTimeout(() => URL.revokeObjectURL(a.href), 5000);
  });
export function clearPreview() {
  if (picture.value) URL.revokeObjectURL(picture.value);
  picture.value = '';
  preview.value = '';
}
export async function viewFile(f: Doc) {
  doc.value = f;
  selectedTasks.value = tasksFor(f).map((t) => t.id);
  ui.modal = '资料详情';
  clearPreview();
  preview.value = '加载中…';
  try {
    await flush();
    let image: Blob | undefined,
      text = '';
    if (desktop) {
      const data = await invoke<{ image?: number[]; text?: string; partial?: boolean }>('preview', {
        path: f.path,
      });
      if (data.image) image = new Blob([new Uint8Array(data.image)]);
      text = (data.text || '') + (data.partial ? '\n…仅预览前 128 KB' : '');
    } else {
      const file = await browserFile(f.path);
      if (/^image\/(png|jpeg|webp|gif)$/.test(file.type)) image = file;
      else if (/^text\//.test(file.type)) text = await file.slice(0, 131072).text();
      else text = '该格式暂不支持预览，可下载后查看';
    }
    if (doc.value?.id !== f.id || ui.modal !== '资料详情') return;
    if (image) picture.value = URL.createObjectURL(image);
    preview.value = text || '空文件';
  } catch (e) {
    if (doc.value?.id === f.id) preview.value = String(e);
  }
}
