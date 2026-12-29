<script setup lang="ts">
import { computed, ref, watch, nextTick } from 'vue';
import { ChevronLeft, ChevronRight } from 'lucide-vue-next';
import { day, monday, shift, today, db, deadline, weekday, short } from './store';
const props = defineProps<{ value: string; mini?: boolean }>();
const emit = defineEmits<{ select: [date: string] }>();
const month = ref((props.value || today.value).slice(0, 7));
const grid = ref<HTMLElement>();
const days = computed(() => {
  const start = monday(month.value + '-01');
  const end = new Date(month.value + '-01T12:00');
  end.setMonth(end.getMonth() + 1);
  const rows = Math.ceil((Date.parse(day(end)) - Date.parse(start)) / 604800000);
  return Array.from({ length: rows * 7 }, (_, i) => shift(start, i));
});
const marks = computed(() => {
  const marks = new Map<string, { kind: number; names: string[] }>();
  if (!props.mini) return marks;
  for (const t of db.todos) {
    if (!t.due || t.done) continue;
    const k = deadline(t).kind;
    const mark = marks.get(t.due) || { names: [], kind: k };
    if (k === 0 || mark.kind === 1) mark.kind = k;
    mark.names.push(t.name);
    marks.set(t.due, mark);
  }
  return marks;
});
function hint(d: string) {
  const names = marks.value.get(d)?.names;
  return (
    short(d) +
    ' ' +
    weekday(d) +
    (names ? ' · ' + names.length + ' 项待办\n' + names.slice(0, 4).join('\n') : '')
  );
}
function go(n: number) {
  const d = new Date(month.value + '-01T12:00');
  d.setMonth(d.getMonth() + n);
  month.value = day(d).slice(0, 7);
}
function pick(d: string) {
  month.value = d.slice(0, 7);
  emit('select', d);
}
const target = computed(() => (props.value.startsWith(month.value) ? props.value : month.value + '-01'));
async function move(e: KeyboardEvent, date: string) {
  const delta = ({ ArrowLeft: -1, ArrowRight: 1, ArrowUp: -7, ArrowDown: 7 } as Record<string, number>)[
    e.key
  ];
  if (!delta) return;
  e.preventDefault();
  const next = shift(date, delta);
  month.value = next.slice(0, 7);
  await nextTick();
  grid.value?.querySelector<HTMLButtonElement>('[aria-label="' + next + '"]')?.focus();
}
watch(
  () => props.value,
  (d) => {
    month.value = (d || today.value).slice(0, 7);
  },
);
</script>
<template>
  <div class="row sectionTitle monthBar">
    <h3 aria-live="polite">{{ month.slice(0, 4) }}年{{ +month.slice(-2) }}月</h3>
    <i /><button title="上个月" @click="go(-1)"><ChevronLeft /></button
    ><button v-if="mini" class="backToday" @click="pick(today)">今天</button
    ><button title="下个月" @click="go(1)"><ChevronRight /></button>
  </div>
  <div class="days" ref="grid">
    <small v-for="d in '一二三四五六日'" :key="d">{{ d }}</small>
    <button
      v-for="d in days"
      :key="d"
      :title="hint(d)"
      :aria-label="d"
      :aria-current="d === today ? 'date' : undefined"
      :aria-pressed="d === value"
      :tabindex="d === target ? 0 : -1"
      :class="{ out: !d.startsWith(month), chosenDay: d === value, current: d === today }"
      @click="pick(d)"
      @keydown="move($event, d)"
    >
      {{ +d.slice(-2) }}<b v-if="marks.has(d)" :class="'kind' + marks.get(d)?.kind" />
    </button>
  </div>
</template>
