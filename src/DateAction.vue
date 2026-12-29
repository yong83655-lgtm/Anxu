<script setup lang="ts">
import { ref } from 'vue';
import { CalendarClock, CalendarX2 } from 'lucide-vue-next';
import { PopoverRoot, PopoverTrigger, PopoverPortal, PopoverContent } from 'reka-ui';
import MonthPicker from './MonthPicker.vue';
import { today, shift, monday } from './store';
defineProps<{ date: string; label: string }>();
const emit = defineEmits<{ select: [date: string] }>();
const open = ref(false);
function apply(d: string) {
  open.value = false;
  emit('select', d);
}
</script>
<template>
  <PopoverRoot v-model:open="open">
    <PopoverTrigger :aria-label="label" :title="label" class="pickDate"
      ><CalendarClock /><slot
    /></PopoverTrigger>
    <PopoverPortal to=".app">
      <PopoverContent
        class="datePopup"
        :side-offset="7"
        :collision-padding="12"
        align="end"
        :aria-label="label"
      >
        <div class="row shortcutsDate">
          <button @click="apply(today)">今天</button><button @click="apply(shift(today, 1))">明天</button
          ><button @click="apply(shift(monday(today), 7))">下周一</button>
        </div>
        <MonthPicker :value="date" @select="apply" />
        <button class="clearDate" @click="apply('')"><CalendarX2 />取消日期和时间</button>
      </PopoverContent>
    </PopoverPortal>
  </PopoverRoot>
</template>
