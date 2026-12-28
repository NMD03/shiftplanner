import { computed, reactive, watch } from 'vue';
import type { AlarmPreferences } from './wasm';

const KEY = 'alarm-preferences';
export const MAX_MINUTES = 1440;

/** Both variants are kept, so switching between them does not lose numbers. An empty input is ''. */
interface AlarmForm {
  mode: 'parts' | 'total';
  preparation_minutes: number | '';
  commute_minutes: number | '';
  buffer_minutes: number | '';
  total_minutes: number | '';
}

export const alarmForm = reactive<AlarmForm>({
  mode: 'parts',
  preparation_minutes: '',
  commute_minutes: '',
  buffer_minutes: '',
  total_minutes: '',
  ...JSON.parse(localStorage.getItem(KEY) ?? '{}'),
});
watch(alarmForm, () => localStorage.setItem(KEY, JSON.stringify(alarmForm)));

function isValid(value: number | ''): value is number {
  return Number.isInteger(value) && Number(value) >= 0 && Number(value) <= MAX_MINUTES;
}

/** `null` until all inputs of the chosen variant are valid. */
export const alarmPreferences = computed<AlarmPreferences | null>(() => {
  const { mode, preparation_minutes, commute_minutes, buffer_minutes, total_minutes } = alarmForm;

  if (mode === 'total') {
    return isValid(total_minutes) ? { type: 'Total', total_minutes } : null;
  }
  return isValid(preparation_minutes) && isValid(commute_minutes) && isValid(buffer_minutes)
    ? { type: 'Parts', preparation_minutes, commute_minutes, buffer_minutes }
    : null;
});

export const leadMinutes = computed(() => {
  const preferences = alarmPreferences.value;
  if (!preferences) return null;

  return preferences.type === 'Total'
    ? preferences.total_minutes
    : preferences.preparation_minutes + preferences.commute_minutes + preferences.buffer_minutes;
});
