<script setup lang="ts">
import { ref, computed, onMounted, nextTick, watch } from 'vue';
import {
  LayoutDashboard,
  CircleCheck,
  Archive,
  Settings,
  PanelLeft,
  Sun,
  Moon,
  Check,
  ArrowRight,
  LoaderCircle,
  FolderClosed,
  Search,
  Minus,
  Square,
  X,
  HardDrive,
  Star,
  Trash2,
  FolderOpen,
  Download,
  FileText,
  Plus,
  Upload,
  Paperclip,
  ArrowUpRight,
  CornerDownLeft,
  NotebookPen,
  FilePlus2,
} from 'lucide-vue-next';
import {
  db,
  ui,
  init,
  win,
  closeApp,
  nav,
  task,
  editTask,
  saveTask,
  note,
  editNote,
  saveNote,
  doc,
  output,
  remove,
  contains,
  toggle,
  undone,
  undo,
  selectedTasks,
  saveLinks,
  library,
  filesFor,
  attention,
  sourceFor,
  taskFromNote,
  dateLabel,
  openStorage,
  today,
  deadline,
} from './store';
import {
  dropping,
  watchDrops,
  preview,
  picture,
  viewFile,
  reveal,
  openFile,
  upload,
  convert,
  clearPreview,
  bytes,
} from './files';
import Dashboard from './Dashboard.vue';
import Tasks from './Tasks.vue';
import Library from './Library.vue';
const pages = { 工作台: LayoutDashboard, 待办: CircleCheck, 资料库: Archive };
const linking = ref(false);
const match = ref('');
const fileOptions = computed(() => library.value.filter((f) => contains(f.name, match.value)));
const taskOptions = computed(() =>
  db.todos
    .filter((t) => contains(t.name, match.value))
    .sort(
      (a, b) =>
        Number(!!b.fileIds?.includes(doc.value?.id || '')) -
        Number(!!a.fileIds?.includes(doc.value?.id || '')),
    ),
);
const query = ref(''),
  colors = [
    ['青竹', '#08796d'],
    ['海蓝', '#3263a1'],
    ['鸢尾', '#5956c6'],
    ['玫瑰', '#a04878'],
  ];
const results = computed(() =>
  [
    ...db.todos.map((t) => ({ type: '待办', name: t.name, extra: t.note, open: () => editTask(t) })),
    ...db.notes.map((n) => ({ type: '随手记', name: n.name, extra: n.body, open: () => editNote(n) })),
    ...library.value.map((f) => ({ type: '资料', name: f.name, extra: f.relative, open: () => viewFile(f) })),
  ]
    .filter((x) => contains(x.name + ' ' + x.extra, query.value))
    .slice(0, 80),
);
const dialog = ref<HTMLDialogElement>(),
  cursor = ref(0),
  pending = ref(''),
  discard = ref(false),
  validation = ref(''),
  baseline = ref('');
const form = computed(() =>
  ui.modal === '待办'
    ? task.value
    : ui.modal === '随手记'
      ? note.value
      : ui.modal === '资料详情'
        ? selectedTasks.value
        : null,
);
const dirty = computed(() => !!form.value && baseline.value !== JSON.stringify(form.value));
const heading = computed(() =>
  ui.modal === '待办'
    ? task.value?.id
      ? '待办详情'
      : '新建待办'
    : ui.modal === '随手记'
      ? note.value?.id
        ? '编辑随手记'
        : '新建随手记'
      : ui.modal,
);
const deletion = computed(() =>
  ui.modal === '资料详情'
    ? '移除资料记录和关联？本地文件将保留。'
    : ui.modal === '随手记'
      ? '删除随手记？已生成的待办将保留。'
      : '删除待办？关联的资料和随手记将保留。',
);
const canRemove = computed(
  () => ui.modal === '资料详情' || (ui.modal === '待办' ? task.value?.id : note.value?.id),
);
function follow(fn: () => void) {
  if (ui.busy || pending.value || discard.value) return;
  if (dirty.value) {
    validation.value = '请先保存修改，再打开关联记录';
    return;
  }
  fn();
}
let opener: HTMLElement | null = null;
function dismiss() {
  if (ui.busy) return;
  if (discard.value || pending.value) {
    discard.value = false;
    pending.value = '';
    return;
  }
  if (dirty.value) {
    ui.slot = undefined;
    discard.value = true;
    nextTick(() => dialog.value?.querySelector<HTMLButtonElement>('.continue')?.focus());
    return;
  }
  ui.modal = '';
}
function invalid(msg: string, field = '.big') {
  validation.value = msg;
  dialog.value?.querySelector<HTMLInputElement>(field)?.focus();
}
function commit() {
  if (ui.busy || discard.value || pending.value) return;
  validation.value = '';
  if (ui.modal === '待办' && task.value) {
    const v = task.value;
    if (!v.name.trim()) return invalid('请输入待办名称');
    if ((v.time || v.end) && !v.due) return invalid('请先选择日期', '#taskDay');
    if (v.time && !v.end) return invalid('请填写截止时间', '#taskEnd');
    if (v.end && v.time && v.end <= v.time) return invalid('截止时间应晚于开始时间', '#taskEnd');
    saveTask();
  } else if (ui.modal === '随手记' && note.value) {
    if (!note.value.name.trim() && !note.value.body.trim()) return invalid('请填写标题或正文');
    saveNote();
  } else if (ui.modal === '资料详情') saveLinks();
}
function moveIndex(delta: number) {
  if (!results.value.length) return;
  cursor.value = (cursor.value + delta + results.value.length) % results.value.length;
  nextTick(() => dialog.value?.querySelector('.result.active')?.scrollIntoView({ block: 'nearest' }));
}
watch(query, () => (cursor.value = 0));
watch(
  () => ui.modal,
  async (m, last) => {
    if (!last) {
      opener = document.activeElement as HTMLElement;
      ui.toast = '';
    }
    pending.value = '';
    discard.value = false;
    validation.value = '';
    query.value = '';
    match.value = '';
    linking.value = false;
    if (last === '资料详情') clearPreview();
    cursor.value = 0;
    baseline.value = JSON.stringify(form.value);
    if (m !== '待办') ui.slot = undefined;
    if (!m) dialog.value?.close();
    await nextTick();
    if (m && dialog.value) {
      if (!dialog.value.open) dialog.value.showModal();
      dialog.value.querySelector('.modal')?.scrollTo(0, 0);
      dialog.value.querySelector<HTMLElement>('.big, .close')?.focus();
      dialog.value.querySelector<HTMLInputElement>('input.big')?.focus();
    } else if (opener?.isConnected) opener.focus();
    else document.querySelector<HTMLElement>('aside .active')?.focus();
  },
);
onMounted(() => {
  watchDrops(
    () =>
      ui.ready &&
      ((!ui.modal && ui.page === '资料库') ||
        (ui.modal === '待办' && !ui.slot && !discard.value && !pending.value)),
  );
  init(() => {
    if (ui.busy) return false;
    if (!dirty.value) return true;
    ui.slot = undefined;
    discard.value = true;
    return false;
  });
  window.addEventListener('keydown', (e) => {
    if (e.isComposing || !ui.ready) return;
    if (ui.modal) {
      if (e.ctrlKey && e.key === 'Enter') {
        e.preventDefault();
        commit();
      }
      if (e.key === 'Escape') {
        e.preventDefault();
        dismiss();
      }
      return;
    }
    if (e.ctrlKey && e.key.toLowerCase() === 'n') {
      e.preventDefault();
      if (e.shiftKey) editNote();
      else editTask(undefined, { due: ui.page === '待办' && ui.calendar ? ui.date : today.value });
      return;
    }
    if (e.ctrlKey && e.key.toLowerCase() === 'k') {
      e.preventDefault();
      ui.modal = '搜索';
    }
  });
});
function erase() {
  if (ui.busy) return;
  if (ui.modal === '待办' && task.value) remove(db.todos, task.value);
  else if (ui.modal === '随手记' && note.value) {
    for (const t of db.todos) if (t.noteId === note.value.id) delete t.noteId;
    remove(db.notes, note.value);
  } else if (ui.modal === '资料详情' && doc.value) {
    const id = doc.value.id;
    for (const t of db.todos) if (t.fileIds?.includes(id)) t.fileIds = t.fileIds.filter((v) => v !== id);
    remove(db.files, doc.value);
  }
  ui.modal = '';
}
</script>
<template>
  <div
    class="app"
    :class="{ dark: db.dark, small: ui.collapsed, web: !win }"
    :style="{ '--accent': db.accent }"
  >
    <div class="titlebar row" data-tauri-drag-region @dblclick.self="win?.toggleMaximize()">
      <template v-if="win"
        ><button aria-label="最小化" @click="win.minimize()"><Minus /></button
        ><button aria-label="最大化" @click="win.toggleMaximize()"><Square /></button
        ><button aria-label="关闭" @click="closeApp"><X /></button
      ></template>
    </div>
    <aside v-if="ui.ready">
      <div class="brand row">
        <img src="../logo.svg" alt="" width="32" /><b>案序 <em>R</em></b
        ><i /><button title="切换侧边栏" :aria-expanded="!ui.collapsed" @click="ui.collapsed = !ui.collapsed">
          <PanelLeft />
        </button>
      </div>
      <button aria-keyshortcuts="Control+k" class="nav search" @click="ui.modal = '搜索'" title="搜索">
        <Search /><span>搜索</span><i /><kbd>Ctrl K</kbd>
      </button>
      <small class="groupTitle">工作空间</small>
      <button
        class="nav"
        v-for="(icon, key) in pages"
        :key="key"
        :title="key"
        :aria-label="key"
        :aria-current="ui.page === key ? 'page' : undefined"
        :class="{ active: ui.page === key }"
        @click="nav(key)"
      >
        <component :is="icon" /><span>{{ key }}</span
        ><i /><small
          class="attention"
          title="逾期或 24 小时内到期"
          v-if="key === '待办' && attention.length"
          >{{ attention.length }}</small
        >
      </button>
      <i />
      <button v-if="win" class="storage row" :title="'打开程序目录 · ' + ui.root" @click="openStorage()">
        <HardDrive /><span>便携工作区</span><i /><ArrowUpRight />
      </button>
      <div v-else class="storage row"><HardDrive /><span>浏览器预览</span></div>
      <div class="row themes">
        <button title="设置" aria-label="设置" @click="ui.modal = '设置'">
          <Settings /><span>设置</span></button
        ><i />
        <button
          :title="db.dark ? '浅色' : '深色'"
          :aria-label="db.dark ? '浅色' : '深色'"
          @click="db.dark = !db.dark"
        >
          <Sun v-if="db.dark" /><Moon v-else />
        </button>
      </div>
    </aside>
    <main v-if="ui.ready">
      <Dashboard v-if="ui.page === '工作台'" />
      <Tasks v-else-if="ui.page === '待办'" />
      <Library v-else />
      <div v-if="dropping && !ui.modal" class="dropCover"><Upload />松开鼠标，复制到资料库</div>
    </main>
    <dialog
      class="overlay"
      :class="{ slotOverlay: !!ui.slot }"
      ref="dialog"
      v-if="ui.modal"
      :aria-label="heading"
      @cancel.prevent="dismiss"
      @click.self="dismiss"
    >
      <div
        v-if="ui.slot && task"
        class="modal slotEditor"
        :style="{
          left: 'clamp(12px,' + ui.slot.x + 'px,calc(100vw - 342px))',
          top: 'clamp(48px,' + ui.slot.y + 'px,calc(100vh - 145px))',
        }"
        @input="validation = ''"
      >
        <div class="row">
          <input
            class="big"
            aria-label="待办名称"
            v-model="task.name"
            placeholder="写一条待办"
            @keydown.enter="!$event.isComposing && commit()"
          />
          <button title="关闭弹窗" class="close" @click="dismiss"><X /></button>
        </div>
        <div class="row">
          <small>{{ dateLabel(task.due) }} · {{ task.time }} – {{ task.end }}</small
          ><i />
          <button class="link" @click="ui.slot = undefined">详情</button>
          <button class="primary" title="添加待办" @click="commit"><CornerDownLeft /></button>
        </div>
        <small v-if="validation" role="alert" class="late">{{ validation }}</small>
      </div>
      <div
        v-else
        class="modal"
        :class="{ editor: ui.modal === '资料详情' || ui.modal === '随手记' }"
        @input="validation = ''"
      >
        <div class="crumb row">
          <h3>{{ heading }}</h3>
          <i /><button class="close" title="关闭弹窗" @click="dismiss"><X /></button>
        </div>
        <template v-if="ui.modal === '待办' && task">
          <label
            >待办名称<input
              class="big"
              v-model="task.name"
              placeholder="要做什么？"
              @keydown.enter="!$event.isComposing && commit()"
          /></label>
          <div class="fields">
            <label
              >日期<input
                id="taskDay"
                type="date"
                v-model="task.due"
                @change="!task.due && (task.time = task.end = '')"
            /></label>
            <label>开始时间（选填）<input type="time" id="taskTime" v-model="task.time" /></label>
            <label>截止时间<input type="time" id="taskEnd" v-model="task.end" /></label>
          </div>
          <div class="row options">
            <button
              class="box"
              :aria-pressed="task.star"
              :class="{ gold: task.star }"
              @click="task.star = !task.star"
            >
              <Star />重要
            </button>
            <button class="box" :class="{ green: task.done }" @click="toggle(task)">
              <CircleCheck />{{ task.done ? '已完成' : '待完成' }}
            </button>
            <i />
            <small
              v-if="!task.done"
              :class="{ late: deadline(task).kind === 0, yellow: deadline(task).kind === 2 }"
              >{{
                !task.due
                  ? '未安排日期'
                  : deadline(task).text || (!task.end ? '当天结束时截止' : '提前 24 小时提醒')
              }}</small
            >
          </div>
          <label>备注<textarea v-model="task.note" placeholder="补充待办细节…"></textarea></label>
          <button
            v-if="sourceFor(task)"
            class="link source"
            @click="follow(() => editNote(sourceFor(task!)))"
          >
            <NotebookPen />来自随手记<span class="clip">{{ sourceFor(task)?.name }}</span
            ><ArrowUpRight />
          </button>
          <div class="row relationHeader">
            <Paperclip /><b>关联资料</b><small>{{ task.fileIds?.length || '' }}</small
            ><i />
            <button v-if="library.length" :aria-expanded="linking" class="link" @click="linking = !linking">
              {{ linking ? '收起选择' : '从资料库选择' }}
            </button>
            <button class="box" :disabled="ui.busy || !!ui.error" @click="upload(true)">
              <Upload />上传资料
            </button>
          </div>
          <div v-if="linking" class="picker">
            <input type="search" v-model="match" placeholder="搜索资料" aria-label="搜索资料" />
            <div class="scroll checks">
              <label v-for="f in fileOptions" :key="f.id"
                ><input type="checkbox" v-model="task.fileIds" :value="f.id" /><span
                  class="clip"
                  :title="f.path"
                  >{{ f.name }}</span
                ><i /><small>{{ bytes(f.size) }}</small></label
              >
              <small v-if="!fileOptions.length">没有匹配的资料</small>
            </div>
          </div>
          <div v-else class="linked">
            <div class="row" v-for="f in filesFor(task)" :key="f.id">
              <button class="link" @click="follow(() => viewFile(f))" :title="f.name">
                <FileText /><span class="clip">{{ f.name }}</span></button
              ><i />
              <button title="解除关联" @click="task.fileIds = task.fileIds?.filter((id) => id !== f.id)">
                <X />
              </button>
            </div>
          </div>
          <small class="hint">支持拖入文件。上传后立即入库，保存待办时关联。</small>
        </template>
        <template v-if="ui.modal === '随手记' && note">
          <div class="row">
            <input
              class="big"
              aria-label="随手记标题"
              placeholder="标题可留空，自动取正文首行"
              v-model="note.name"
            /><button title="收藏" :class="{ gold: note.star }" @click="note.star = !note.star">
              <Star />
            </button>
          </div>
          <textarea
            aria-label="随手记正文"
            class="body"
            placeholder="记下想法…"
            v-model="note.body"
          ></textarea>
          <div v-if="note.id" class="linked">
            <button class="link" @click="follow(() => taskFromNote(note!))"><Plus />转为待办</button>
            <button
              v-for="t in db.todos.filter((t) => t.noteId === note!.id)"
              @click="follow(() => editTask(t))"
            >
              <CircleCheck />{{ t.name }}<ArrowUpRight />
            </button>
          </div>
        </template>
        <template v-if="ui.modal === '资料详情' && doc">
          <div class="row">
            <FileText class="blue" />
            <h3 class="clip" :title="doc.name">{{ doc.name }}</h3>
            <small>{{ bytes(doc.size) }}</small
            ><i />
            <button class="box" @click="openFile(doc)">
              <ArrowUpRight />{{ win ? '打开文件' : '下载' }}
            </button>
            <button v-if="win" class="box" @click="reveal(doc)"><FolderOpen />在文件夹中显示</button>
          </div>
          <div class="row" v-if="win">
            <small>{{ doc.managed ? '本地副本' : '原路径' }} · {{ doc.path }}</small
            ><i /><button v-if="!doc.managed" class="link" :disabled="ui.busy" @click="convert(doc)">
              转为本地副本
            </button>
          </div>
          <img :alt="doc.name" class="picture" v-if="picture" :src="picture" />
          <pre v-else>{{ preview }}</pre>
          <div class="row relationHeader">
            <b>关联待办</b><small>已选 {{ selectedTasks.length }} 项</small><i />
            <button class="link" @click="follow(() => editTask(undefined, { fileIds: [doc!.id] }))">
              <FilePlus2 />新建待办
            </button>
          </div>
          <div class="picker" v-if="db.todos.length">
            <input type="search" v-model="match" placeholder="搜索待办" aria-label="搜索待办" />
            <div class="scroll checks">
              <div v-for="t in taskOptions" :key="t.id" class="row">
                <label
                  ><input type="checkbox" v-model="selectedTasks" :value="t.id" /><span
                    class="clip"
                    :class="{ done: t.done }"
                    >{{ t.name }}</span
                  ><i /><small>{{ t.done ? '已完成' : dateLabel(t.due) }}</small></label
                >
                <button title="查看待办" @click="follow(() => editTask(t))"><ArrowUpRight /></button>
              </div>
              <small v-if="!taskOptions.length">没有匹配的待办</small>
            </div>
          </div>
          <small v-else>没有待办，可直接用此资料新建。</small>
        </template>
        <template v-if="ui.modal === '搜索'">
          <input
            class="big"
            aria-label="搜索待办、随手记和资料"
            role="combobox"
            aria-expanded="true"
            aria-controls="results"
            :aria-activedescendant="results.length ? 'item-' + cursor : undefined"
            placeholder="搜索待办、随手记和资料"
            v-model="query"
            @keydown.down.prevent="moveIndex(1)"
            @keydown.up.prevent="moveIndex(-1)"
            @keydown.enter="!$event.isComposing && results[cursor]?.open()"
          />
          <div id="results" role="listbox">
            <button
              v-for="(r, j) in results"
              class="line result"
              role="option"
              :id="'item-' + j"
              :class="{ active: j === cursor }"
              :aria-selected="j === cursor"
              @click="r.open()"
            >
              <component
                :is="r.type === '随手记' ? NotebookPen : r.type === '待办' ? CircleCheck : FileText"
              /><span class="clip">{{ r.name }}</span
              ><i /><small>{{ r.type }}</small>
            </button>
          </div>
          <p v-if="!results.length">没有找到相关内容</p>
          <small v-else
            >{{ results.length === 80 ? '显示前 80 项 · ' : '' }}↑ ↓ 选择　Enter 打开　Esc 关闭</small
          >
        </template>
        <template v-if="ui.modal === '设置' || ui.modal === '关闭确认'">
          <template v-if="ui.modal === '设置'">
            <div class="row pref">
              <b>外观</b><i />
              <div class="tabs">
                <button :aria-pressed="!db.dark" :class="{ chosen: !db.dark }" @click="db.dark = false">
                  <Sun />浅色
                </button>
                <button :aria-pressed="db.dark" :class="{ chosen: db.dark }" @click="db.dark = true">
                  <Moon />深色
                </button>
              </div>
            </div>
            <div class="row pref">
              <b>主题色</b><i />
              <button
                v-for="[name, c] in colors"
                :key="c"
                :title="name"
                :aria-label="name"
                :aria-pressed="db.accent === c"
                class="swatch"
                :style="{ background: c }"
                @click="db.accent = c"
              >
                <Check v-if="db.accent === c" />
              </button>
            </div>
            <div class="localPanel" v-if="win">
              <div class="row">
                <HardDrive /><b>便携工作区</b><i /><button class="link" @click="openStorage()">
                  打开目录<ArrowUpRight />
                </button>
              </div>
              <small>{{ ui.root }}</small>
              <button class="row folderRow" title="打开数据目录" @click="openStorage('data')">
                <FolderClosed />工作数据<i /><small>data / workspace.db</small><ArrowRight />
              </button>
              <button class="row folderRow" title="打开资料库目录" @click="openStorage('library')">
                <FolderClosed />资料文件<i /><small>library</small><ArrowRight />
              </button>
              <small>迁移或备份时，退出应用后一起复制程序和这两个文件夹。</small>
            </div>
            <small v-else>预览使用浏览器本地存储。</small>
            <div class="shortcuts">
              <span>搜索 <kbd>Ctrl K</kbd></span
              ><span>新建待办 <kbd>Ctrl N</kbd></span
              ><span>随手记 <kbd>Ctrl Shift N</kbd></span>
            </div>
            <p class="muted">待办提前 24 小时在应用内提醒，最后 1 小时加强提示。</p>
          </template>
          <p v-else class="late">{{ ui.error }} 可先导出当前更改。</p>
          <div class="row">
            <button class="box" @click="output('AnxuR.json', JSON.stringify(db, null, 2))">
              <Download />导出记录和路径</button
            ><i /><small>案序 R 0.5.0</small>
          </div>
          <button v-if="ui.modal === '关闭确认'" @click="win?.destroy()">放弃未保存更改并关闭</button>
        </template>

        <footer v-if="form">
          <span v-if="validation && !discard && !pending" class="late" role="alert">{{ validation }}</span>
          <template v-if="discard"
            ><span>要放弃未保存的修改吗？</span><i /><button class="box continue" @click="discard = false">
              继续编辑</button
            ><button class="danger" @click="ui.modal = ''">放弃修改</button></template
          >
          <template v-else-if="pending"
            ><span>{{ pending }}</span
            ><i /><button @click="pending = ''">取消</button
            ><button class="danger" @click="erase">确认移除</button></template
          >
          <template v-else>
            <button v-if="canRemove" title="移除" @click="pending = deletion"><Trash2 /></button>
            <i /><button class="box" :disabled="ui.busy" @click="dismiss">取消</button>
            <button class="primary" :disabled="ui.busy" @click="commit">保存 <kbd>Ctrl ↵</kbd></button>
          </template>
        </footer>
      </div>
      <div v-if="dropping" class="dropCover"><Upload />松开鼠标，上传并选中资料</div>
      <div class="toast" role="status" v-if="ui.toast || ui.busy">
        <LoaderCircle v-if="ui.busy" class="spinner" />{{ ui.busy ? '正在复制资料…' : ui.toast }}
      </div>
    </dialog>
    <div role="status" class="toast" v-if="!ui.modal && (ui.busy || ui.toast)">
      <LoaderCircle v-if="ui.busy" class="spinner" />{{ ui.busy ? '正在复制资料…' : ui.toast
      }}<button v-if="undone && !ui.busy" @click="undo">撤销</button>
    </div>
    <div class="error" role="alert" v-if="ui.error">{{ ui.error }}</div>
  </div>
</template>
