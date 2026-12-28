import { computed, reactive, watch } from 'vue';
import type { AlarmPreferences, LeadTime } from './wasm';

const KEY = 'alarm-preferences';
export const MAX_MINUTES = 1440;

/** Both variants are kept, so switching between them does not lose numbers. An empty input is ''. */
export interface AlarmForm {
  mode: 'parts' | 'total';
  preparation_minutes: number | '';
  commute_minutes: number | '';
  buffer_minutes: number | '';
  total_minutes: number | '';
  /** Such as "11:00", or '' for no limit. */
  no_alarm_from: string;
  no_alarm_codes: string[];
}

export const alarmForm = reactive<AlarmForm>({
  mode: 'parts',
  preparation_minutes: '',
  commute_minutes: '',
  buffer_minutes: '',
  total_minutes: '',
  no_alarm_from: '',
  no_alarm_codes: [],
  ...JSON.parse(localStorage.getItem(KEY) ?? '{}'),
});
watch(alarmForm, () => localStorage.setItem(KEY, JSON.stringify(alarmForm)));

function isValid(value: number | ''): value is number {
  return Number.isInteger(value) && Number(value) >= 0 && Number(value) <= MAX_MINUTES;
}

/** `null` until all inputs of the chosen variant are valid. */
const lead = computed<LeadTime | null>(() => {
  const { mode, preparation_minutes, commute_minutes, buffer_minutes, total_minutes } = alarmForm;

  if (mode === 'total') {
    return isValid(total_minutes) ? { type: 'Total', total_minutes } : null;
  }
  return isValid(preparation_minutes) && isValid(commute_minutes) && isValid(buffer_minutes)
    ? { type: 'Parts', preparation_minutes, commute_minutes, buffer_minutes }
    : null;
});

export const leadMinutes = computed(() => {
  if (!lead.value) return null;

  return lead.value.type === 'Total'
    ? lead.value.total_minutes
    : lead.value.preparation_minutes + lead.value.commute_minutes + lead.value.buffer_minutes;
});

export const noAlarmFromMinutes = computed(() => {
  if (!alarmForm.no_alarm_from) return undefined;

  const [hours, minutes] = alarmForm.no_alarm_from.split(':').map(Number);
  return hours * 60 + minutes;
});

/** `null` until the lead time is set up. */
export const alarmPreferences = computed<AlarmPreferences | null>(
  () =>
    lead.value && {
      lead: lead.value,
      no_alarm_from_minutes: noAlarmFromMinutes.value,
      no_alarm_codes: [...alarmForm.no_alarm_codes],
    },
);
