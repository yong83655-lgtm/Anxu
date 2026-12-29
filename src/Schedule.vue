<script setup lang="ts">
import { computed, ref, onMounted, onUnmounted, watch, nextTick } from 'vue';
import { Solar, HolidayUtil } from 'lunar-typescript';
import {
  CalendarDays,
  ChevronLeft,
  ChevronRight,
  PanelRightClose,
  PanelRightOpen,
  ListChecks,
  Plus,
  Check,
} from 'lucide-vue-next';
import {
  deadline,
  byDeadline,
  timeLabel,
  now as tick,
  ui,
  today,
  day,
  short,
  monday,
  shift,
  editTask,
  toggle,
  type Todo,
} from './store';

import Quick from './Quick.vue';
const props = defineProps<{ tasks: Todo[] }>();
const view = ref('周'),
  aside = ref(true),
  scroller = ref<HTMLElement>();
const clock = computed(() => new Date(tick.value));
const kinds = ['已逾期', '待完成', '即将截止', '已完成'];
const weekNames = '一二三四五六日';
const weekly = computed(() => view.value === '周');
const month = computed(() => ui.date.slice(0, 7));
const week = computed(() => monday(ui.date));
const columns = computed(() => {
  const start = weekly.value ? week.value : monday(month.value + '-01');
  const end = new Date(month.value + '-01T12:00');
  end.setMonth(end.getMonth() + 1);
  const rows = weekly.value ? 1 : Math.ceil((Date.parse(day(end)) - Date.parse(start)) / 604800000);
  return Array.from({ length: 7 * rows }, (_, i) => {
    const date = shift(start, i),
      [y, m, d] = date.split('-').map(Number);
    const s = Solar.fromYmd(y, m, d),
      l = s.getLunar(),
      holiday = HolidayUtil.getHoliday(y, m, d);
    const festival = s.getFestivals()[0]?.replace('元旦节', '元旦') || l.getFestivals()[0] || l.getJieQi();
    const lunar = festival || (l.getDay() === 1 ? l.getMonthInChinese() + '月' : l.getDayInChinese());
    return {
      date,
      n: d,
      lunar,
      festival,
      weekday: '周' + weekNames[i % 7],
      mark: holiday ? (holiday.isWork() ? '班' : '休') : '',
      rest: holiday ? !holiday.isWork() : i % 7 > 4,
    };
  });
});
const range = computed(() => {
  const last = shift(week.value, 6);
  return weekly.value
    ? (week.value.slice(0, 4) === today.value.slice(0, 4) ? '' : week.value.slice(0, 4) + '年') +
        short(week.value) +
        ' – ' +
        (last.slice(0, 4) !== week.value.slice(0, 4) ? last.slice(0, 4) + '年' : '') +
        short(last)
    : month.value.slice(0, 4) + '年' + Number(month.value.slice(-2)) + '月';
});
type Entry = {
  date: string;
  name: string;
  time: string;
  end: string;
  kind: number;
  open: () => void;
  task: Todo;
};
const entries = computed(() => {
  const map = new Map<string, Entry[]>();
  function insert(e: Entry) {
    if (!e.date) return;
    if (!map.has(e.date)) map.set(e.date, []);
    map.get(e.date)!.push(e);
  }
  for (const t of props.tasks)
    insert({
      date: t.due,
      name: t.name,
      time: t.time || t.end || '',
      end: t.time && t.end ? t.end : '',
      kind: deadline(t).kind,
      task: t,
      open: () => editTask(t),
    });
  for (const list of map.values()) list.sort((a, b) => byDeadline(a.task, b.task));
  return map;
});
const at = (d: string) => entries.value.get(d) || [];
const upcoming = computed(() =>
  Array.from({ length: 14 }, (_, i) => shift(ui.date, i)).filter((d, i) => !i || at(d).length),
);
const stamp = (s: string) => Number(s.slice(0, 2)) * 60 + Number(s.slice(-2));
const now = computed(() => clock.value.getHours() * 60 + clock.value.getMinutes());
const timeStr = (m: number) =>
  String(Math.floor(m / 60)).padStart(2, '0') + ':' + String(m % 60).padStart(2, '0');
const timed = computed(() =>
  columns.value.map((c) => {
    const boxes = at(c.date)
      .filter((e) => e.time)
      .sort((a, b) => a.time.localeCompare(b.time))
      .map((e) => {
        const start = stamp(e.time),
          end = Math.min(1440, e.end ? stamp(e.end) : start + 30);
        return { e, start, end: Math.max(start + 24, end), col: 0, cols: 1 };
      });
    let group: typeof boxes = [],
      lanes: number[] = [],
      until = 0;
    function finish() {
      for (const b of group) b.cols = lanes.length;
    }
    for (const b of boxes) {
      if (b.start >= until) {
        finish();
        group = [];
        lanes = [];
      }
      const free = lanes.findIndex((end) => end <= b.start);
      b.col = free < 0 ? lanes.length : free;
      lanes[b.col] = b.end;
      group.push(b);
      until = Math.max(until, b.end);
    }
    finish();
    return boxes;
  }),
);
function select(d: string) {
  ui.date = d;
  aside.value = true;
}
function navigate(n: number) {
  if (!n) {
    ui.date = today.value;
    position();
    return;
  }
  if (weekly.value) ui.date = shift(ui.date, n * 7);
  else {
    const d = new Date(month.value + '-01T12:00');
    d.setMonth(d.getMonth() + n + 1, 0);
    d.setDate(Math.min(d.getDate(), +ui.date.slice(-2)));
    ui.date = day(d);
  }
}
function create(date: string, minute?: number, end?: number) {
  ui.date = date;
  editTask(undefined, {
    due: date,
    time: minute === undefined ? '' : timeStr(minute),
    end: minute === undefined ? '' : timeStr(Math.min(1439, end ?? minute + 60)),
  });
}
const drag = ref<{ date: string; first: number; last: number; pointer: number }>();
const rangePick = computed(() => {
  const d = drag.value;
  if (!d) return ui.slot;
  const start = Math.min(d.first, d.last) * 30;
  const until = d.first === d.last ? start + 60 : (Math.max(d.first, d.last) + 1) * 30;
  return { date: d.date, start, end: Math.min(1439, until) };
});
function startDrag(e: PointerEvent, date: string, index: number) {
  if (e.button !== 0 || !e.isPrimary || e.pointerType === 'touch') return;
  const el = e.currentTarget as HTMLButtonElement;
  el.setPointerCapture(e.pointerId);
  drag.value = { date, first: index, last: index, pointer: e.pointerId };
}
function moveDrag(e: PointerEvent) {
  if (!drag.value || e.pointerId !== drag.value.pointer) return;
  const col = (e.currentTarget as HTMLElement).parentElement!;
  const box = col.getBoundingClientRect();
  drag.value.last = Math.max(0, Math.min(47, Math.floor((48 * (e.clientY - box.top)) / box.height)));
}
function finishDrag(e: PointerEvent) {
  if (!rangePick.value || drag.value?.pointer !== e.pointerId) return;
  const { date, start, end } = rangePick.value;
  drag.value = undefined;
  const bounds = (e.currentTarget as HTMLElement).parentElement!.getBoundingClientRect();
  create(date, start, end);
  ui.slot = {
    date,
    start,
    end,
    x: bounds.right + 6,
    y: Math.max(scroller.value!.getBoundingClientRect().top, bounds.top + (bounds.height * start) / 1440),
  };
}
function cancelDrag(e: KeyboardEvent) {
  if (e.key === 'Escape') drag.value = undefined;
}
onMounted(() => window.addEventListener('keydown', cancelDrag));
onUnmounted(() => window.removeEventListener('keydown', cancelDrag));
const detail = (e: Entry) => [timeLabel(e.task), deadline(e.task).text || kinds[e.kind], e.name].join(' · ');
const position = async () => {
  await nextTick();
  if (scroller.value)
    scroller.value.scrollTop =
      (Math.max(0, Math.min(7 * 60 + 45, ...timed.value.flat().map((b) => b.start - 30))) * 64) / 60;
};
onMounted(position);
watch([view, week], position);
</script>
<template>
  <section class="schedule" :class="{ compact: !aside }">
    <div class="plannerPanel">
      <div class="row calTools">
        <CalendarDays class="blue" /><strong>{{ range }}</strong
        ><i />
        <div class="key row">
          <span v-for="(k, index) in kinds" :class="'kind' + index"><b />{{ k }}</span>
        </div>
        <div class="tabs">
          <button
            v-for="k in ['周', '月']"
            :aria-pressed="view === k"
            :class="{ chosen: view === k }"
            @click="view = k"
          >
            {{ k }}
          </button>
        </div>
        <button :title="'上一' + view" @click="navigate(-1)"><ChevronLeft /></button
        ><button @click="navigate(0)">今天</button
        ><button :title="'下一' + view" @click="navigate(1)"><ChevronRight /></button>
        <button v-if="!aside" title="显示日程" @click="aside = true"><PanelRightOpen /></button>
      </div>
      <div v-if="weekly" class="weekGrid">
        <div class="calRow weekHead">
          <div />
          <button
            v-for="c in columns"
            :key="c.date"
            :aria-pressed="ui.date === c.date"
            :aria-label="c.date"
            :class="{ rest: c.rest, picked: ui.date === c.date, now: c.date === today }"
            @click="select(c.date)"
          >
            <span>{{ c.weekday }}</span
            ><strong>{{ c.n }}</strong
            ><small :class="{ festival: c.festival }">{{ c.lunar }}</small
            ><sup v-if="c.mark">{{ c.mark }}</sup>
          </button>
        </div>
        <div class="calRow allDay">
          <div>全天</div>
          <div
            v-for="c in columns"
            :class="{ rest: c.rest, picked: ui.date === c.date }"
            @click.self="create(c.date)"
            title="点击空白处添加全天待办"
          >
            <button
              v-for="e in at(c.date).filter((v) => !v.time)"
              class="event calEntry"
              :class="['kind' + e.kind, { done: e.task?.done }]"
              :title="detail(e)"
              @click="e.open"
            >
              {{ e.kind === 0 ? '逾期 · ' : e.kind === 2 ? '临期 · ' : '' }}{{ e.name }}
            </button>
          </div>
        </div>
        <div ref="scroller" class="scroll timeScroll">
          <div class="calRow hourGrid">
            <div class="ruler">
              <span v-for="h in 23">{{ h }}:00</span>
            </div>
            <div v-for="(c, j) in columns" :class="{ rest: c.rest, picked: ui.date === c.date }">
              <button
                v-for="slot in 48"
                class="slot"
                :title="c.date + ' ' + timeStr(30 * (slot - 1)) + ' 新建待办'"
                :tabindex="c.date === ui.date && slot === 19 ? 0 : -1"
                @pointerdown="startDrag($event, c.date, slot - 1)"
                @pointermove="moveDrag"
                @pointerup="finishDrag"
                @lostpointercapture="drag = undefined"
                @click="
                  ($event.detail === 0 || ($event as PointerEvent).pointerType === 'touch') &&
                  create(c.date, (slot - 1) * 30)
                "
              />
              <button
                v-for="b in timed[j]"
                class="event calEntry timed"
                :data-columns="b.cols"
                :class="[
                  'kind' + b.e.kind,
                  {
                    done: b.e.task.done,
                    brief: b.end - b.start <= 40,
                    urgentSlot: deadline(b.e.task).urgent,
                  },
                ]"
                :title="detail(b.e)"
                :style="{
                  top: (Math.min(1416, b.start) / 1440) * 100 + '%',
                  height: ((b.end - b.start) / 1440) * 100 + '%',
                  left: (b.col / b.cols) * 100 + '%',
                  width: 'calc(' + 100 / b.cols + '% - 3px)',
                }"
                @click="b.e.open"
              >
                <b
                  ><span class="calFlag">{{
                    b.e.kind === 0 ? '逾期 · ' : b.e.kind === 2 ? '临期 · ' : ''
                  }}</span
                  >{{ b.e.name }}</b
                ><span v-if="b.end - b.start > 40"
                  >{{ b.e.time }}<em v-if="b.e.end"> – {{ b.e.end }}</em></span
                >
              </button>
              <div
                class="dragRange"
                v-if="rangePick?.date === c.date"
                :style="{
                  top: rangePick.start / 14.4 + '%',
                  height: (rangePick.end - rangePick.start) / 14.4 + '%',
                }"
              >
                {{ timeStr(rangePick.start) }} – {{ timeStr(rangePick.end) }}
              </div>
              <div v-if="c.date === today" class="nowLine" :style="{ top: (now / 1440) * 100 + '%' }" />
            </div>
          </div>
        </div>
      </div>
      <div
        v-else
        class="monthGrid scroll"
        :style="{ gridTemplateRows: '36px repeat(' + columns.length / 7 + ',minmax(70px,1fr))' }"
      >
        <strong v-for="d in weekNames">周{{ d }}</strong>
        <div
          v-for="c in columns"
          :key="c.date"
          :class="{
            rest: c.rest,
            picked: ui.date === c.date,
            now: c.date === today,
            off: !c.date.startsWith(month),
          }"
          @click.self="select(c.date)"
        >
          <button class="monthDate" :aria-label="c.date" @click="select(c.date)">
            <strong>{{ c.n }}</strong
            ><small :class="{ festival: c.festival }">{{ c.mark || c.lunar }}</small>
          </button>
          <button
            v-for="e in at(c.date).slice(0, at(c.date).length > 2 ? 1 : 2)"
            class="event calEntry"
            :class="['kind' + e.kind, { done: e.task?.done }]"
            :title="detail(e)"
            @click="e.open"
          >
            <span class="calFlag">{{ e.kind === 0 ? '逾期 ' : e.kind === 2 ? '临期 ' : '' }}</span
            ><span class="calTime">{{ e.time }}</span> {{ e.name }}
          </button>
          <button v-if="at(c.date).length > 2" class="moreEntries" @click="select(c.date)">
            另 {{ at(c.date).length - 1 }} 项
          </button>
        </div>
      </div>
    </div>
    <div class="plannerPanel scheduleSide" v-if="aside">
      <div class="row calTools">
        <ListChecks class="green" /><b>待办</b><small>{{ short(ui.date) }}起两周</small><i /><button
          title="收起日程"
          @click="aside = false"
        >
          <PanelRightClose />
        </button>
      </div>
      <div class="agendaPanel">
        <Quick :date="ui.date" />
        <div class="scroll timeList" :key="ui.date">
          <template v-for="(d, i) in upcoming" :key="d">
            <div class="dayGroup" :class="{ first: !i }">
              <div class="row">
                <b v-if="d === today">今天</b>{{ short(d) }} · 周{{
                  '日一二三四五六'[new Date(d + 'T12:00').getDay()]
                }}<i /><button :title="d + ' 添加待办'" @click="create(d)"><Plus /></button>
              </div>
              <small v-if="!at(d).length">这天没有安排</small>
              <div
                class="agendaItem row"
                v-for="e in at(d)"
                :class="['kind' + e.kind, { urgentSlot: deadline(e.task).urgent }]"
              >
                <button
                  class="dot"
                  :class="{ checked: e.task.done }"
                  title="切换完成状态"
                  @click="toggle(e.task)"
                >
                  <Check v-if="e.task.done" />
                </button>
                <button @click="e.open" :title="detail(e)" :class="{ done: e.task?.done }">
                  <span>{{ e.name }}</span
                  ><small
                    >{{ timeLabel(e.task)
                    }}<span class="sideState">{{ deadline(e.task).text || kinds[e.kind] }}</span></small
                  >
                </button>
              </div>
            </div>
            <div v-if="!i" class="nextTitle">接下来</div>
          </template>
          <small v-if="upcoming.length === 1">之后两周没有安排</small>
        </div>
      </div>
    </div>
  </section>
</template>
