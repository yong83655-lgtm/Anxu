<script setup lang="ts">
import { computed, ref, watch } from 'vue';
import {
  ArrowUpRight,
  CalendarDays,
  Notebook,
  AlarmClock,
  ChevronRight,
  Plus,
  NotebookPen,
  ArrowRightFromLine,
  CalendarCheck,
  Star,
  SquarePen,
} from 'lucide-vue-next';
import {
  db,
  day,
  today,
  weekday,
  short,
  dateLabel,
  editTask,
  editNote,
  taskFromNote,
  showTasks,
  attention,
  byDeadline,
  deadline,
} from './store';
import Scenery from './Scenery.vue';
import MonthPicker from './MonthPicker.vue';
import TaskRow from './TaskRow.vue';
import Quick from './Quick.vue';
const selected = ref(today.value),
  filter = ref('全部');
function select(d: string) {
  selected.value = d;
  filter.value = '选中日';
}
function reset() {
  selected.value = today.value;
  filter.value = '全部';
}
watch(today, (d, old) => {
  if (selected.value === old) {
    selected.value = d;
  }
});
const focusDay = computed(() => (filter.value === '选中日' ? selected.value : today.value));
const visible = computed(() => {
  const tasks =
    filter.value === '提醒'
      ? attention.value
      : filter.value === '选中日'
        ? db.todos.filter((t) => t.due === selected.value)
        : db.todos.filter((t) => !t.done);
  return [...tasks].sort(byDeadline);
});
const late = computed(() => attention.value.filter((t) => deadline(t).kind === 0).length);
const soon = computed(() => attention.value.length - late.value);
const notes = computed(() =>
  [...db.notes].sort((a, b) => Number(b.star) - Number(a.star) || b.updated - a.updated),
);
function added(d: string) {
  if (filter.value === '提醒' || !d) reset();
  else if (d !== focusDay.value) select(d);
}
const noteTask = (id: string) => db.todos.find((t) => t.noteId === id);
</script>
<template>
  <header>
    工作台<small class="todayStamp">{{ today.slice(0, 4) }}年{{ short(today) }}　{{ weekday(today) }}</small
    ><i /><button class="primary" @click="editTask(undefined, { due: focusDay })"><Plus />新建待办</button>
  </header>
  <section class="dashboard">
    <article class="paper focusCard">
      <div class="summary">
        <Scenery />
        <div class="summaryText">
          <h2>
            我的待办<small>{{ db.todos.filter((t) => !t.done).length }}</small>
          </h2>
          <button class="summaryLink" v-if="attention.length" @click="filter = '提醒'">
            <AlarmClock /><strong v-if="late" class="late">{{ late }} 项逾期</strong>
            <strong v-if="soon" class="yellow">{{ soon }} 项即将截止</strong>
            <ChevronRight />
          </button>
          <span class="muted" v-else>未来 24 小时内没有待办到期</span>
        </div>
      </div>
      <div class="row listTools">
        <div class="tabs filterTabs">
          <button :aria-pressed="filter === '全部'" :class="{ chosen: filter === '全部' }" @click="reset">
            全部未完成
          </button>
          <button
            :aria-pressed="filter === '选中日'"
            :class="{ chosen: filter === '选中日' }"
            @click="select(selected)"
          >
            {{ selected === today ? '今天' : dateLabel(selected) }}
          </button>
          <button
            :aria-pressed="filter === '提醒'"
            :class="{ chosen: filter === '提醒' }"
            @click="filter = '提醒'"
          >
            截止提醒
          </button>
        </div>
        <i />
        <button class="link" @click="showTasks(false, focusDay)">时间线<ArrowUpRight /></button>
      </div>
      <Quick :date="focusDay" full @added="added" />
      <div class="scroll daily" :key="filter + focusDay">
        <TaskRow v-for="t in visible" :key="t.id" :t="t" dated />
        <div v-if="!visible.length" class="center">
          <CalendarCheck /><b>{{
            filter === '提醒'
              ? '暂无逾期或临期待办'
              : filter === '选中日'
                ? '这天还没有安排'
                : '暂时没有未完成的待办'
          }}</b
          ><button class="link" v-if="filter !== '提醒'" @click="editTask(undefined, { due: focusDay })">
            安排一件事<Plus />
          </button>
        </div>
      </div>
    </article>
    <article class="paper mini">
      <MonthPicker :value="focusDay" mini @select="select" />
      <div class="row miniFoot">
        <small class="row"
          ><CalendarDays />{{ dateLabel(focusDay) }} ·
          {{ db.todos.filter((t) => t.due === focusDay && !t.done).length }} 项待办</small
        ><i /><button class="link" @click="showTasks(true, focusDay)">打开日历<ArrowUpRight /></button>
      </div>
    </article>
    <article class="paper memo">
      <div class="row sectionTitle">
        <NotebookPen class="blue" />
        <h3>随手记</h3>
        <small v-if="notes.length">{{ notes.length }}</small
        ><i />
        <button class="link" @click="editNote()"><SquarePen />写一条</button>
      </div>
      <div class="scroll notes">
        <div v-for="n in notes" :key="n.id" class="memoRow row">
          <span class="noteMark" :class="{ fav: n.star }"
            ><Star v-if="n.star" class="gold" /><Notebook v-else /></span
          ><button class="memoName" @click="editNote(n)" :title="n.name">
            <span class="row"
              ><b class="clip">{{ n.name }}</b></span
            >
            <small class="clip"
              >{{ dateLabel(day(new Date(n.updated)))
              }}{{ n.body && n.body !== n.name ? ' · ' + n.body : '' }}</small
            >
          </button>
          <button v-if="noteTask(n.id)" class="link" title="查看关联待办" @click="editTask(noteTask(n.id))">
            已关联<ArrowUpRight />
          </button>
          <button v-else title="转为待办" @click="taskFromNote(n)"><ArrowRightFromLine />转待办</button>
        </div>
        <button v-if="!notes.length" class="blankMemo" @click="editNote()">
          <Plus />记下想法，稍后可转为待办
        </button>
      </div>
    </article>
  </section>
</template>
