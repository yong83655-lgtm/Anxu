<script setup lang="ts">
import { ref, computed } from 'vue';
import {
  FileText,
  FileImage,
  FileSpreadsheet,
  Upload,
  Search,
  FolderOpen,
  Link2,
  ChevronRight,
  HardDrive,
  ArrowUpDown,
  ArrowUp,
  ArrowDown,
  LoaderCircle,
  FilePlus2,
} from 'lucide-vue-next';
import { library, ui, openStorage, desktop, tasksFor, contains, day, dateLabel, editTask } from './store';
import { upload, viewFile, bytes, reveal } from './files';
const search = ref(''),
  filter = ref('全部资料');
const sort = ref<'name' | 'size' | 'updated'>('updated');
const asc = ref(false);
function reorder(k: typeof sort.value) {
  asc.value = k === sort.value ? !asc.value : k === 'name';
  sort.value = k;
}
const columns = [
  ['name', '文件名'],
  ['size', '大小'],
  ['updated', '入库日期'],
] as const;
function symbol(key: string) {
  return sort.value !== key ? ArrowUpDown : asc.value ? ArrowUp : ArrowDown;
}
const rows = computed(() =>
  library.value
    .map((f) => ({ f, tasks: tasksFor(f) }))
    .filter(
      ({ f, tasks }) =>
        (filter.value === '全部资料' || (filter.value === '已关联' ? !!tasks.length : !tasks.length)) &&
        contains([f.name, ...tasks.map((t) => t.name)].join(' '), search.value),
    )
    .sort(({ f: a }, { f: b }) => {
      const key = sort.value;
      const diff =
        key === 'name' ? a.name.localeCompare(b.name, 'zh-CN', { numeric: true }) : a[key] - b[key];
      return asc.value ? diff : -diff;
    }),
);
const icon = (name: string) =>
  /\.(png|jpe?g|webp|gif|bmp)$/i.test(name)
    ? FileImage
    : /\.(xlsx?|csv)$/i.test(name)
      ? FileSpreadsheet
      : FileText;
</script>
<template>
  <header>
    资料库 <small>{{ library.length }} 份</small><i />
    <button v-if="desktop" class="box" title="打开资料库文件夹" @click="openStorage('library')">
      <FolderOpen />打开文件夹</button
    ><button class="primary" :disabled="ui.busy || !!ui.error" @click="upload()">
      <LoaderCircle v-if="ui.busy" class="spinner" /><Upload v-else />上传资料
    </button>
  </header>
  <div class="row filesTools">
    <label class="box"
      ><Search /><input
        aria-label="搜索资料"
        v-model="search"
        type="search"
        placeholder="搜索文件或关联待办" /></label
    ><i />
    <div class="tabs">
      <button
        v-for="k in ['全部资料', '已关联', '未关联']"
        :aria-pressed="filter === k"
        :class="{ chosen: filter === k }"
        @click="filter = k"
      >
        {{ k }}
      </button>
    </div>
  </div>
  <div class="scroll files">
    <div v-if="!rows.length" class="empty">
      <Upload />
      <h3>{{ library.length ? '未找到资料' : '上传第一份资料' }}</h3>
      <button v-if="!library.length" class="link" @click="upload()">选择本地文件</button>
      <button
        v-else
        class="link"
        @click="
          filter = '全部资料';
          search = '';
        "
      >
        清除筛选
      </button>
    </div>
    <template v-else>
      <div class="fileGrid fileHead">
        <template v-for="[key, title] in columns" :key="key">
          <button :title="'按' + title + '排序'" @click="reorder(key)">
            {{ title }}<component :is="symbol(key)" />
          </button>
          <span v-if="key === 'name'">关联待办</span> </template
        ><span />
      </div>
      <div v-for="{ f, tasks } in rows" :key="f.id" class="fileGrid fileRow">
        <button
          class="fileName"
          :data-type="f.name.split('.').at(-1)?.toLowerCase()"
          :title="f.name"
          @click="viewFile(f)"
        >
          <component :is="icon(f.name)" /><b class="clip">{{ f.name }}</b
          ><small v-if="!f.managed">原路径</small>
        </button>
        <button class="fileLinks" :class="{ link: tasks.length }" title="管理关联待办" @click="viewFile(f)">
          <Link2 /><span class="clip">{{ tasks[0]?.name || '关联待办' }}</span
          ><small v-if="tasks.length > 1">+{{ tasks.length - 1 }}</small>
        </button>
        <small>{{ bytes(f.size) }}</small>
        <small>{{ f.managed ? dateLabel(day(new Date(f.updated))) : '—' }}</small>
        <div class="row fileActions">
          <button title="用此资料新建待办" @click="editTask(undefined, { fileIds: [f.id] })">
            <FilePlus2 />
          </button>
          <button v-if="desktop" title="在文件夹中显示" @click="reveal(f)"><FolderOpen /></button>
          <button title="资料详情" @click="viewFile(f)"><ChevronRight /></button>
        </div>
      </div>
    </template>
  </div>
  <div class="row libraryFoot">
    <HardDrive />{{ desktop ? '支持拖入文件 · 副本保存到程序目录下的 library' : '浏览器本地存储' }}<i />{{
      rows.length
    }}
    份资料 · {{ bytes(rows.reduce((sum, r) => sum + r.f.size, 0)) }}
  </div>
</template>
