<script setup lang="ts">
import { computed, onMounted, reactive, ref, shallowRef, watch } from 'vue';
import { readPdf } from './services/pdf';
import { loadMonths, monthKey, saveMonth } from './services/storage';
import {
  alarmTimes,
  calendarFile,
  compareSchedules,
  employeeLabels,
  errorMessage,
  loadWasm,
  parseSchedule,
  type AlarmPreferences,
  type DayAssignment,
  type MonthlySchedule,
  type ScheduleChange,
  type TextFragment,
} from './services/wasm';

const fragments = shallowRef<TextFragment[]>([]);
const labels = ref<string[]>([]);
const selected = ref('');
const schedule = shallowRef<MonthlySchedule | null>(null);
const error = ref('');

const PREFERENCES_KEY = 'alarm-preferences';
const MAX_MINUTES = 1440;

// An empty input is ''.
const preferences = reactive<Record<keyof AlarmPreferences, number | ''>>(
  JSON.parse(localStorage.getItem(PREFERENCES_KEY) ?? 'null') ?? {
    preparation_minutes: '',
    commute_minutes: '',
    buffer_minutes: '',
  },
);
watch(preferences, () => localStorage.setItem(PREFERENCES_KEY, JSON.stringify(preferences)));

const alarms = computed(() => {
  const complete = Object.values(preferences).every(
    (value) => Number.isInteger(value) && Number(value) >= 0 && Number(value) <= MAX_MINUTES,
  );
  if (!schedule.value || !complete) return null;

  return alarmTimes(schedule.value, { ...preferences } as AlarmPreferences);
});

const months = shallowRef(loadMonths());

// A person is only selected while a month from a PDF is shown, not for a saved month.
const imported = computed(() => selected.value !== '' && schedule.value !== null);
const savedVersion = computed(() => schedule.value && months.value[monthKey(schedule.value)]);
const changes = computed(() => {
  if (!imported.value || !schedule.value || savedVersion.value?.label !== selected.value) return null;

  return compareSchedules(savedVersion.value.schedule, schedule.value);
});

onMounted(async () => {
  try {
    await loadWasm();
    const now = new Date();
    const current = monthKey({ year: now.getFullYear(), month: now.getMonth() + 1, days: [] });
    const latest = Object.keys(months.value).sort().at(-1);
    if (months.value[current]) openSaved(current);
    else if (latest) openSaved(latest);
  } catch (e) {
    error.value = errorMessage(e);
  }
});

function openSaved(key: string) {
  selected.value = '';
  error.value = '';
  schedule.value = months.value[key].schedule;
}

function onSave() {
  if (!schedule.value) return;

  try {
    months.value = saveMonth({ label: selected.value, schedule: schedule.value });
  } catch (e) {
    error.value = errorMessage(e);
  }
}

const hasShifts = computed(() =>
  schedule.value?.days.some((day) => day.assignment.type === 'Work'),
);

function onExport() {
  if (!schedule.value) return;

  const file = new Blob([calendarFile(schedule.value)], { type: 'text/calendar' });
  const link = document.createElement('a');
  link.href = URL.createObjectURL(file);
  link.download = `shifts-${monthKey(schedule.value)}.ics`;
  link.click();
  // Not immediately: the browser may still be reading the file.
  setTimeout(() => URL.revokeObjectURL(link.href), 10_000);
}

async function onFile(event: Event) {
  const file = (event.target as HTMLInputElement).files?.[0];
  fragments.value = [];
  labels.value = [];
  selected.value = '';
  schedule.value = null;
  error.value = '';
  if (!file) return;

  try {
    fragments.value = await readPdf(file);
    labels.value = await employeeLabels(fragments.value);
  } catch (e) {
    error.value = errorMessage(e);
  }
}

async function onSelect() {
  schedule.value = null;
  error.value = '';

  try {
    schedule.value = await parseSchedule(fragments.value, selected.value);
  } catch (e) {
    error.value = errorMessage(e);
  }
}

function formatDate(date: string): string {
  // Without a time, JavaScript would read the date as UTC and could show the day before.
  return new Date(`${date}T00:00`).toLocaleDateString(undefined, {
    weekday: 'short',
    day: 'numeric',
    month: 'short',
  });
}

function formatTime(minutes: number): string {
  const pad = (value: number) => String(value).padStart(2, '0');
  return `${pad(Math.floor(minutes / 60))}:${pad(minutes % 60)}`;
}

function formatAlarm(alarm: string | undefined, day: string): string {
  if (!alarm) return '';

  const [date, time] = alarm.split('T');
  const shortTime = time.slice(0, 5);
  return date === day ? shortTime : `${formatDate(date)}, ${shortTime}`;
}

function describeChange(change: ScheduleChange): string {
  const from = change.old.code || 'no entry';
  if (change.kind === 'EntryMissing') {
    return `${from} → no entry. Please check: this is not a confirmed day off.`;
  }
  return `${from} → ${change.new.code}`;
}

function describe(assignment: DayAssignment): string {
  switch (assignment.type) {
    case 'Work':
      return `${formatTime(assignment.start_minutes)} – ${formatTime(assignment.end_minutes)}`;
    case 'DayOff':
      return 'Day off';
    case 'Vacation':
      return 'Vacation';
    case 'Unassigned':
      return 'No entry';
  }
}
</script>

<template>
  <main>
    <h1>Shiftplanner</h1>

    <label>
      Schedule PDF
      <input type="file" accept="application/pdf" @change="onFile" />
    </label>

    <label v-if="labels.length">
      Your name
      <select v-model="selected" @change="onSelect">
        <option value="" disabled>Please choose</option>
        <option v-for="label in labels" :key="label">{{ label }}</option>
      </select>
    </label>

    <fieldset>
      <legend>Alarm times in minutes</legend>
      <label>
        Getting ready
        <input v-model="preferences.preparation_minutes" type="number" min="0" :max="MAX_MINUTES" />
      </label>
      <label>
        Commute
        <input v-model="preferences.commute_minutes" type="number" min="0" :max="MAX_MINUTES" />
      </label>
      <label>
        Buffer
        <input v-model="preferences.buffer_minutes" type="number" min="0" :max="MAX_MINUTES" />
      </label>
    </fieldset>

    <nav v-if="Object.keys(months).length" aria-label="Saved months">
      Saved months:
      <button v-for="key in Object.keys(months).sort()" :key="key" type="button" @click="openSaved(key)">
        {{ key }}
      </button>
    </nav>

    <section v-if="imported">
      <p v-if="savedVersion && !changes">
        The saved version of this month belongs to {{ savedVersion.label }}. Saving replaces it.
      </p>
      <p v-else-if="changes && !changes.length" role="status">This month is saved.</p>
      <template v-else-if="changes">
        <h2>Changes since the saved version</h2>
        <ul>
          <li v-for="change in changes" :key="change.new.date">
            {{ formatDate(change.new.date) }}: {{ describeChange(change) }}
          </li>
        </ul>
      </template>
      <button v-if="!changes || changes.length" type="button" @click="onSave">
        {{ savedVersion ? 'Replace saved month' : 'Save month' }}
      </button>
    </section>

    <p v-if="hasShifts">
      <button type="button" @click="onExport">Download calendar file</button>
    </p>

    <p v-if="schedule && !alarms">
      Enter all three alarm times as whole minutes (0 to {{ MAX_MINUTES }}) to see when to wake up.
    </p>

    <p v-if="error" class="error" role="alert">{{ error }}</p>

    <table v-if="schedule">
      <caption>{{ schedule.month }}/{{ schedule.year }}</caption>
      <thead>
        <tr>
          <th scope="col">Date</th>
          <th scope="col">Code</th>
          <th scope="col">Shift</th>
          <th v-if="alarms" scope="col">Alarm</th>
        </tr>
      </thead>
      <tbody>
        <tr v-for="(day, index) in schedule.days" :key="day.date" :class="day.assignment.type">
          <td>{{ formatDate(day.date) }}</td>
          <td>{{ day.code }}</td>
          <td>{{ describe(day.assignment) }}</td>
          <td v-if="alarms">{{ formatAlarm(alarms[index], day.date) }}</td>
        </tr>
      </tbody>
    </table>
  </main>
</template>

<style>
:root {
  color-scheme: light dark;
  font-family: system-ui, sans-serif;
}

main {
  max-width: 32rem;
  margin: 0 auto;
  padding: 1rem;
}

label {
  display: block;
  margin-block: 1rem;
}

button {
  font-size: 1rem;
}

input,
select {
  display: block;
  margin-top: 0.25rem;
  font-size: 1rem;
}

table {
  width: 100%;
  border-collapse: collapse;
}

caption {
  font-weight: bold;
  text-align: left;
}

th,
td {
  padding: 0.4rem;
  text-align: left;
  border-bottom: 1px solid color-mix(in srgb, currentColor 20%, transparent);
}

.Work {
  font-weight: 600;
}

.error {
  color: light-dark(#b00020, #ff8a8a);
}
</style>
