<script setup lang="ts">
import { defineAsyncComponent, onMounted, computed, ref, watch, nextTick } from 'vue';
import { CalendarDays, Plus, ListTree, CalendarCheck, AlarmClock } from 'lucide-vue-next';
import {
  ui,
  db,
  today,
  shift,
  weekday,
  dateLabel,
  editTask,
  byDeadline,
  attention,
  type Todo,
  short,
} from './store';
const Schedule = defineAsyncComponent(() => import('./Schedule.vue'));
import TaskRow from './TaskRow.vue';
const filter = ref('全部'),
  list = ref<HTMLElement>();
const groups = computed(() => {
  const map = new Map<string, Todo[]>();
  const source =
    filter.value === '截止提醒'
      ? attention.value
      : db.todos.filter((t) => filter.value === '全部' || (filter.value === '已完成' ? t.done : !t.done));
  const ordered = [...source].sort(
    (a, b) => (a.due || '9999').localeCompare(b.due || '9999') || byDeadline(a, b),
  );
  for (const t of ordered) {
    if (!map.has(t.due)) map.set(t.due, []);
    map.get(t.due)!.push(t);
  }
  return Array.from(map, ([date, tasks]) => ({ date, tasks }));
});
function calendar(date: string) {
  ui.date = date;
  ui.calendar = true;
}
watch(
  () => ui.calendar,
  async (value) => {
    if (value) return;
    filter.value = '全部';
    await nextTick();
    list.value?.querySelector('[data-day="' + ui.date + '"]')?.scrollIntoView({ block: 'nearest' });
  },
);
watch(filter, () => list.value?.scrollTo(0, 0));
function locate(d: string) {
  const children = Array.from(list.value?.querySelectorAll<HTMLElement>('[data-day]') || []);
  const target = children.find((e) => e.dataset.day! >= d) || children.at(-1);
  target?.scrollIntoView({
    block: 'start',
    behavior: matchMedia('(prefers-reduced-motion: reduce)').matches ? 'instant' : 'smooth',
  });
}
onMounted(() => {
  if (ui.landing) {
    locate(ui.landing);
    ui.landing = '';
  }
});
</script>
<template>
  <header>
    待办
    <div class="tabs">
      <button :class="{ chosen: !ui.calendar }" :aria-pressed="!ui.calendar" @click="ui.calendar = false">
        <ListTree />时间线
      </button>
      <button :class="{ chosen: ui.calendar }" :aria-pressed="ui.calendar" @click="ui.calendar = true">
        <CalendarDays />日历
      </button>
    </div>
    <i />
    <button
      v-if="ui.calendar && attention.length"
      class="reminderLink"
      @click="
        ui.calendar = false;
        nextTick(() => (filter = '截止提醒'));
      "
    >
      <AlarmClock />截止提醒 {{ attention.length }}
    </button>
    <button class="primary" @click="editTask(undefined, { due: ui.calendar ? ui.date : today })">
      <Plus />新建待办
    </button>
  </header>
  <Schedule v-if="ui.calendar" :tasks="db.todos" />
  <template v-else>
    <div class="row timelineTools">
      <button
        v-for="k in ['全部', '未完成', '截止提醒', '已完成']"
        :aria-pressed="filter === k"
        :class="{ selected: filter === k }"
        @click="filter = k"
      >
        {{ k }}<b v-if="k === '截止提醒' && attention.length">{{ attention.length }}</b></button
      ><i />
      <button v-if="groups.some((g) => g.date === today)" class="link" @click="locate(today)">
        <CalendarDays />定位今天
      </button>
    </div>
    <div ref="list" class="scroll timeline">
      <section v-for="g in groups" :key="g.date" :data-day="g.date" :class="{ isToday: g.date === today }">
        <div class="groupLabel">
          <b>{{ g.date === today ? '今天' : g.date === shift(today, 1) ? '明天' : dateLabel(g.date) }}</b>
          <small v-if="g.date"
            >{{ g.date === today || g.date === shift(today, 1) ? short(g.date) + ' · ' : ''
            }}{{ weekday(g.date) }}</small
          >
          <div class="row groupActions">
            <button v-if="g.date" class="link" title="在日历中查看" @click="calendar(g.date)">
              <CalendarDays />
            </button>
            <button title="添加到此组" @click="editTask(undefined, { due: g.date })"><Plus /></button>
          </div>
        </div>
        <div class="paper">
          <TaskRow v-for="t in g.tasks" :key="t.id" :t="t" />
        </div>
      </section>
      <div class="empty" v-if="!groups.length">
        <CalendarCheck />
        <h3>{{ filter === '全部' ? '还没有待办' : '没有符合条件的待办' }}</h3>
        <button class="link" @click="filter === '全部' ? editTask() : (filter = '全部')">
          {{ filter === '全部' ? '新建第一条待办' : '查看全部' }}
        </button>
      </div>
    </div>
  </template>
</template>
