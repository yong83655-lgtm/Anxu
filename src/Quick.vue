<script setup lang="ts">
import { ref, watch } from 'vue';
import { Plus, CornerDownLeft } from 'lucide-vue-next';
import { dateLabel, addTask, today, toast, editTask } from './store';
import DateAction from './DateAction.vue';
const props = defineProps<{ date: string; full?: boolean }>();
const emit = defineEmits<{ added: [date: string] }>();
const input = ref<HTMLInputElement>(),
  name = ref(''),
  due = ref(props.date);
watch(
  () => props.date,
  (d) => (due.value = d),
);
function create() {
  if (name.value.trim()) {
    addTask(name.value, due.value);
    name.value = '';
    toast(due.value ? '已添加到' + dateLabel(due.value) : '已添加到未安排');
    emit('added', due.value);
    due.value = props.date;
  }
  input.value?.focus();
}
function detail() {
  editTask(undefined, { name: name.value.trim(), due: due.value });
  name.value = '';
}
</script>
<template>
  <div class="row quick">
    <button title="新建完整待办" @click="detail"><Plus /></button>
    <input
      ref="input"
      v-model="name"
      :aria-label="'快速添加待办 · ' + dateLabel(due)"
      :placeholder="full ? '添加待办，回车保存' : '添加到' + (due === today ? '今天' : dateLabel(due))"
      @keydown.enter.exact="!$event.isComposing && create()"
      @keydown.ctrl.enter.prevent.stop="!$event.isComposing && detail()"
    />
    <DateAction v-if="full" :date="due" label="选择添加日期" @select="due = $event">{{
      due === today ? '今天' : dateLabel(due)
    }}</DateAction>
    <button v-if="name.trim()" title="确认添加" class="primary" @click="create"><CornerDownLeft /></button>
  </div>
</template>
