<script setup lang="ts">
import { computed } from 'vue';
import { Check, Star, Paperclip, AlarmClock, TriangleAlert, NotebookPen } from 'lucide-vue-next';
import DateAction from './DateAction.vue';
import {
  type Todo,
  reschedule,
  deadline,
  editTask,
  toggle,
  today,
  dateLabel,
  timeLabel,
  sourceFor,
} from './store';
const props = defineProps<{ t: Todo; dated?: boolean }>();
const state = computed(() => deadline(props.t));
const label = computed(() =>
  [
    props.dated && props.t.due ? (props.t.due === today.value ? '今天' : dateLabel(props.t.due)) : '',
    timeLabel(props.t),
  ]
    .filter(Boolean)
    .join(' · '),
);
</script>
<template>
  <div class="row todoRow" :class="['kind' + state.kind, { urgent: state.urgent }]">
    <button
      class="dot"
      :class="{ checked: t.done }"
      :aria-label="(t.done ? '恢复 ' : '完成 ') + t.name"
      @click="toggle(t)"
    >
      <Check v-if="t.done" />
    </button>
    <button class="row todoMain" :title="t.name + ' · ' + label" @click="editTask(t)">
      <span class="todoTitle">
        <b class="clip" :class="{ done: t.done }">{{ t.name }}</b>
        <small class="row"
          ><span>{{ label }}</span>
          <span class="row" v-if="t.fileIds?.length"><Paperclip />{{ t.fileIds.length }}</span>
          <span v-if="sourceFor(t)" class="row"><NotebookPen />随手记</span>
        </small>
      </span>
      <span v-if="state.text" class="badge"
        ><TriangleAlert v-if="state.kind === 0" /><AlarmClock v-else-if="state.kind === 2" />{{
          state.text
        }}</span
      >
    </button>
    <DateAction v-if="!t.done" :date="t.due" :label="'改期 ' + t.name" @select="reschedule(t, $event)" />
    <button
      class="starBtn"
      :title="t.star ? '取消重要' : '标为重要'"
      :aria-label="(t.star ? '取消重要 ' : '标为重要 ') + t.name"
      :aria-pressed="t.star"
      :class="{ gold: t.star }"
      @click="t.star = !t.star"
    >
      <Star />
    </button>
  </div>
</template>
