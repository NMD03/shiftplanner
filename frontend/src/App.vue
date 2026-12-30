<script setup lang="ts">
import { computed, onMounted, ref, shallowRef } from 'vue';
import AlarmSettings from './components/AlarmSettings.vue';
import AppStatus from './components/AppStatus.vue';
import BackupCard from './components/BackupCard.vue';
import PageTabs from './components/PageTabs.vue';
import SetAlarms from './components/SetAlarms.vue';
import TeamStatistics from './components/TeamStatistics.vue';
import { saveFile } from './services/files';
import { readPdf } from './services/pdf';
import { alarmPreferences } from './services/preferences';
import { hasShortcuts, shortcutLink } from './services/shortcuts';
import { deleteMonth, loadMonths, monthKey, saveMonth, type PersonMonth, type SavedMonths } from './services/storage';
import {
  alarmTimes,
  calendarFile,
  changeDay,
  compareSchedules,
  dayOptions,
  employeeLabels,
  errorMessage,
  loadWasm,
  parseSchedule,
  type DayAssignment,
  type MonthlySchedule,
  type ScheduleChange,
  type TextFragment,
} from './services/wasm';

/** The part of the address after "#" decides which page is shown. */
const page = ref(location.hash);
window.addEventListener('hashchange', () => {
  page.value = location.hash;
  window.scrollTo(0, 0);
});

const ready = ref(false);
const reading = ref(false);
const fileName = ref('');
const fragments = shallowRef<TextFragment[]>([]);
const labels = ref<string[]>([]);
const team = shallowRef<PersonMonth[]>([]);
/** Rows that could not be read, with the reason. */
const unreadable = ref<string[]>([]);
const selected = ref('');
const schedule = shallowRef<MonthlySchedule | null>(null);
const error = ref('');
const months = shallowRef(loadMonths());
const now = ref(new Date());
const editing = ref(false);
const options = computed(() => (editing.value ? dayOptions() : []));

const alarms = computed(() =>
  schedule.value && alarmPreferences.value
    ? alarmTimes(schedule.value, alarmPreferences.value)
    : null,
);

// A person is only selected while a month from a PDF is shown, not for a saved month.
const imported = computed(() => selected.value !== '' && schedule.value !== null);
const savedVersion = computed(() => schedule.value && months.value[monthKey(schedule.value)]);
const changes = computed(() => {
  if (!imported.value || !schedule.value || savedVersion.value?.label !== selected.value) return null;

  return compareSchedules(savedVersion.value.schedule, schedule.value);
});

const teamIsSaved = computed(
  () => JSON.stringify(savedVersion.value?.team) === JSON.stringify(team.value),
);
const needsSave = computed(
  () => imported.value && !(changes.value && !changes.value.length && teamIsSaved.value),
);

const shiftCount = computed(
  () => schedule.value?.days.filter((day) => day.assignment.type === 'Work').length ?? 0,
);

/** The first shift in the saved months that has not ended yet. */
const nextShift = computed(() => {
  if (!ready.value) return null;

  for (const key of Object.keys(months.value).sort()) {
    const saved = months.value[key].schedule;
    const index = saved.days.findIndex((day) => {
      if (day.assignment.type !== 'Work') return false;
      const end = new Date(`${day.date}T00:00`);
      end.setMinutes(day.assignment.end_minutes);
      return end > now.value;
    });
    if (index === -1) continue;

    const alarm = alarmPreferences.value && alarmTimes(saved, alarmPreferences.value)[index];
    return { day: saved.days[index], alarm };
  }
  return null;
});

onMounted(async () => {
  // A page left open overnight would otherwise still show yesterday.
  document.addEventListener('visibilitychange', () => (now.value = new Date()));

  try {
    await loadWasm();
    ready.value = true;
    openCurrent();
  } catch (e) {
    error.value = errorMessage(e);
  }
});

/** This month if it is saved, otherwise the latest one. */
function openCurrent() {
  const current = today().slice(0, 7);
  const latest = Object.keys(months.value).sort().at(-1);
  if (months.value[current]) openSaved(current);
  else if (latest) openSaved(latest);
}

function onBackupLoaded(loaded: SavedMonths) {
  months.value = loaded;
  openCurrent();
}

function openSaved(key: string) {
  editing.value = false;
  selected.value = '';
  error.value = '';
  schedule.value = months.value[key].schedule;
}

function onSave() {
  if (!schedule.value) return;

  try {
    months.value = saveMonth({
      label: selected.value,
      schedule: schedule.value,
      team: team.value,
    });
  } catch (e) {
    error.value = errorMessage(e);
  }
}

function onEdit() {
  if (!schedule.value) return;

  // Leaves the import, so that the page shows the saved month and not the PDF.
  openSaved(monthKey(schedule.value));
  editing.value = true;
}

function onChangeDay(index: number, code: string) {
  if (!schedule.value) return;

  const saved = months.value[monthKey(schedule.value)];
  const { date, code: previous } = schedule.value.days[index];
  const fromPdf = saved.edited?.[date] ?? previous;
  const edited = { ...saved.edited, [date]: fromPdf };
  if (code === fromPdf) delete edited[date];

  try {
    const changed = changeDay(schedule.value, index, code);
    months.value = saveMonth({
      ...saved,
      schedule: changed,
      edited,
      team: saved.team?.map((person) =>
        person.label === saved.label ? { ...person, schedule: changed } : person,
      ),
    });
    schedule.value = changed;
  } catch (e) {
    error.value = errorMessage(e);
  }
}

function onDelete() {
  if (!schedule.value) return;

  const key = monthKey(schedule.value);
  if (!confirm(`Delete ${formatMonth(key)} for everyone from this browser? Your calendar is not changed.`)) return;

  months.value = deleteMonth(key);
  const latest = Object.keys(months.value).sort().at(-1);
  if (latest) openSaved(latest);
  else {
    editing.value = false;
    selected.value = '';
    schedule.value = null;
  }
}

async function onExport() {
  if (!schedule.value) return;

  try {
    const name = `shifts-${monthKey(schedule.value)}.ics`;
    await saveFile(new File([calendarFile(schedule.value)], name, { type: 'text/calendar' }));
  } catch (e) {
    error.value = errorMessage(e);
  }
}

async function onFile(event: Event) {
  const input = event.target as HTMLInputElement;
  const file = input.files?.[0];
  if (!file) return;
  // Otherwise choosing the same file again would not trigger a change.
  input.value = '';

  fileName.value = file.name;
  fragments.value = [];
  editing.value = false;
  labels.value = [];
  team.value = [];
  unreadable.value = [];
  selected.value = '';
  schedule.value = null;
  error.value = '';
  reading.value = true;

  try {
    fragments.value = await readPdf(file);
    labels.value = await employeeLabels(fragments.value);
    await readTeam();
  } catch (e) {
    error.value = errorMessage(e);
  } finally {
    reading.value = false;
  }
}

/** One unreadable row must not keep the user from importing their own. */
async function readTeam() {
  const people: PersonMonth[] = [];
  for (const label of labels.value) {
    try {
      people.push({ label, schedule: await parseSchedule(fragments.value, label) });
    } catch (e) {
      unreadable.value.push(`${label}: ${errorMessage(e)}`);
    }
  }
  team.value = people;
}

async function onSelect() {
  editing.value = false;
  schedule.value = null;
  error.value = '';

  try {
    schedule.value = await parseSchedule(fragments.value, selected.value);
  } catch (e) {
    error.value = errorMessage(e);
  }
}

function today(): string {
  const pad = (value: number) => String(value).padStart(2, '0');
  return `${now.value.getFullYear()}-${pad(now.value.getMonth() + 1)}-${pad(now.value.getDate())}`;
}

function formatDate(date: string): string {
  // Without a time, JavaScript would read the date as UTC and could show the day before.
  return new Date(`${date}T00:00`).toLocaleDateString(undefined, {
    weekday: 'short',
    day: 'numeric',
    month: 'short',
  });
}

function formatMonth(key: string): string {
  return new Date(`${key}-01T00:00`).toLocaleDateString(undefined, {
    month: 'long',
    year: 'numeric',
  });
}

function isWeekend(date: string): boolean {
  return [0, 6].includes(new Date(`${date}T00:00`).getDay());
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

/** The code from the PDF if the user changed this day by hand, otherwise undefined. */
function codeBeforeEdit(date: string): string | undefined {
  return savedVersion.value?.edited?.[date];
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
  <main v-if="page === '#statistics'" class="wide">
    <h1>Shiftplanner</h1>
    <PageTabs current="statistics" />
    <AppStatus :has-months="Object.keys(months).length > 0" />

    <TeamStatistics
      v-if="ready && Object.keys(months).length"
      :months="months"
      :format-month="formatMonth"
    />
    <p v-else-if="ready" class="card">
      There are no saved months yet. <a href="#">Import a schedule</a> and save it first.
    </p>
    <p v-if="error" class="error" role="alert">{{ error }}</p>
  </main>

  <main v-else>
    <h1>Shiftplanner</h1>
    <PageTabs current="schedule" />
    <AppStatus :has-months="Object.keys(months).length > 0" />

    <section v-if="nextShift" class="card next" aria-labelledby="next-title">
      <h2 id="next-title">Next shift</h2>
      <p class="big">{{ formatDate(nextShift.day.date) }}, {{ describe(nextShift.day.assignment) }}</p>
      <p>
        Code {{ nextShift.day.code }}
        <template v-if="nextShift.alarm">
          · Wake up at <strong>{{ formatAlarm(nextShift.alarm, nextShift.day.date) }}</strong>
        </template>
        <template v-else-if="alarmPreferences">· No alarm</template>
      </p>
    </section>

    <section class="card" aria-labelledby="import-title">
      <h2 id="import-title">Import a schedule</h2>
      <p class="muted">The PDF is read on this device and not uploaded.</p>
      <label class="button primary">
        Choose PDF
        <input class="visually-hidden" type="file" accept="application/pdf" @change="onFile" />
      </label>
      <span v-if="fileName" class="file">{{ fileName }}</span>
      <p v-if="reading" role="status">Reading the PDF…</p>

      <label v-if="labels.length" class="person">
        Who are you?
        <select v-model="selected" @change="onSelect">
          <option value="" disabled>Choose your name</option>
          <option v-for="label in labels" :key="label">{{ label }}</option>
        </select>
      </label>

      <p v-if="error" class="error" role="alert">{{ error }}</p>

      <div v-if="imported" class="review">
        <p v-if="savedVersion && !changes" class="warning">
          The saved version of this month belongs to {{ savedVersion.label }}. Saving replaces it.
        </p>
        <p v-else-if="!needsSave" role="status">✓ This month is saved.</p>
        <p v-else-if="changes && !changes.length">
          Your shifts are unchanged, but the team's shifts are new or different.
        </p>
        <template v-else-if="changes">
          <h3>Changes since the saved version</h3>
          <ul>
            <li v-for="change in changes" :key="change.new.date">
              {{ formatDate(change.new.date) }}: {{ describeChange(change) }}
              <strong v-if="codeBeforeEdit(change.new.date) !== undefined">
                You changed this day by hand. Saving the PDF undoes that.
              </strong>
            </li>
          </ul>
        </template>
        <p v-else>Check the month below, then save it on this device.</p>
        <div v-if="unreadable.length" class="warning">
          These people could not be read and are missing from the statistics:
          <ul>
            <li v-for="problem in unreadable" :key="problem">{{ problem }}</li>
          </ul>
        </div>
        <template v-if="needsSave">
          <p class="muted">Saves the shifts of everyone in this PDF, in this browser only.</p>
          <button type="button" class="button primary" @click="onSave">
            {{ savedVersion ? 'Replace saved month' : 'Save month' }}
          </button>
        </template>
      </div>
    </section>

    <AlarmSettings v-if="ready" />

    <SetAlarms
      v-if="ready && hasShortcuts && Object.keys(months).length"
      :months="months"
      :now="now"
      :format-date="formatDate"
    />

    <nav v-if="Object.keys(months).length" aria-label="Saved months">
      <button
        v-for="key in Object.keys(months).sort()"
        :key="key"
        type="button"
        class="button"
        :aria-current="!imported && schedule && monthKey(schedule) === key ? 'true' : undefined"
        @click="openSaved(key)"
      >
        {{ formatMonth(key) }}
      </button>
    </nav>

    <section v-if="schedule" class="card" aria-labelledby="month-title">
      <header>
        <div>
          <h2 id="month-title">{{ formatMonth(monthKey(schedule)) }}</h2>
          <p class="muted">
            {{ shiftCount }} {{ shiftCount === 1 ? 'shift' : 'shifts' }}{{ needsSave ? ' · not saved yet' : '' }}
          </p>
        </div>
        <button v-if="shiftCount" type="button" class="button" @click="onExport">
          Download calendar file
        </button>
      </header>

      <div v-if="hasShortcuts" class="calendar">
        <a class="button primary" :href="shortcutLink(schedule, 'add')">Add to calendar</a>
        <a class="button" :href="shortcutLink(schedule, 'remove')">Remove from calendar</a>
        <p class="muted">
          Both first delete everything in your “Shifts” or “Shifts Google” calendar for this month. They need the Shortcut
          “Shiftplanner”, which you set up once.
        </p>
      </div>

      <div v-if="!needsSave" class="calendar">
        <button v-if="!editing" type="button" class="button" @click="onEdit">Edit shifts</button>
        <template v-else>
          <a v-if="hasShortcuts" class="button primary" :href="shortcutLink(schedule, 'add')">
            Apply changes to calendar
          </a>
          <button type="button" class="button" @click="editing = false">Done</button>
          <p class="muted">
            Changes are saved here right away, but your calendar only changes when you update it.
          </p>
        </template>
      </div>

      <table aria-labelledby="month-title">
        <thead>
          <tr>
            <th scope="col">Date</th>
            <th scope="col">Code</th>
            <th scope="col">Shift</th>
            <th v-if="alarms" scope="col">Alarm</th>
          </tr>
        </thead>
        <tbody>
          <tr
            v-for="(day, index) in schedule.days"
            :key="day.date"
            :class="[day.assignment.type, { weekend: isWeekend(day.date) }]"
            :aria-current="day.date === today() ? 'date' : undefined"
          >
            <td>{{ formatDate(day.date) }}</td>
            <td>
              <select
                v-if="editing"
                :value="day.code"
                :aria-label="`Shift on ${formatDate(day.date)}`"
                @change="onChangeDay(index, ($event.target as HTMLSelectElement).value)"
              >
                <option v-for="[code, assignment] in options" :key="code" :value="code">
                  {{ code || '–' }} · {{ describe(assignment) }}
                </option>
              </select>
              <span
                v-else-if="day.code"
                class="code"
                :data-minutes="day.assignment.type === 'Work' ? day.assignment.paid_minutes : undefined"
                >{{ day.code }}</span
              >
            </td>
            <td>
              {{ describe(day.assignment) }}
              <small v-if="!imported && codeBeforeEdit(day.date) !== undefined" class="edited">
                Changed, was {{ codeBeforeEdit(day.date) || 'empty' }}
              </small>
            </td>
            <td v-if="alarms">
              <template v-if="alarms[index]">{{ formatAlarm(alarms[index], day.date) }}</template>
              <span v-else-if="day.assignment.type === 'Work'" class="no-alarm">No alarm</span>
            </td>
          </tr>
        </tbody>
      </table>

      <button v-if="!needsSave" type="button" class="button delete" @click="onDelete">
        Delete this month
      </button>
    </section>

    <BackupCard v-if="ready" :months="months" :format-month="formatMonth" @loaded="onBackupLoaded" />
  </main>
</template>

<style>
:root {
  color-scheme: light dark;
  --page: light-dark(#f3f5f7, #14181b);
  --card: light-dark(#ffffff, #1f2529);
  --text: light-dark(#1b2226, #e8edf0);
  --muted: light-dark(#56636b, #a3b0b8);
  --line: light-dark(#d9dfe3, #364047);
  --accent: light-dark(#0b6b66, #6fd0c8);
  --on-accent: light-dark(#ffffff, #0d2523);
  --shift: light-dark(#d5eeeb, #1d4845);
  --vacation: light-dark(#fde9c4, #55401a);
  --error: light-dark(#b00020, #ff9a9a);
  font-family: system-ui, sans-serif;
  line-height: 1.45;
  color: var(--text);
  background: var(--page);
}

*,
::before,
::after {
  box-sizing: border-box;
}

body {
  margin: 0;
}

main {
  display: grid;
  gap: 1rem;
  max-width: 40rem;
  margin: 0 auto;
  padding: 1rem;
}

main.wide {
  max-width: 60rem;
}

a {
  color: var(--accent);
}

h1,
h2,
h3,
p {
  margin: 0;
}

h1 {
  font-size: 1.4rem;
}

h2 {
  font-size: 1.1rem;
}

h3 {
  font-size: 1rem;
}

ul {
  margin: 0;
  padding-left: 1.25rem;
}

.card {
  min-width: 0;
  padding: 1rem;
  border: 1px solid var(--line);
  border-radius: 0.75rem;
  background: var(--card);
}

.next {
  border-color: transparent;
  background: var(--shift);
}

.next h2 {
  font-size: 0.95rem;
  font-weight: 500;
}

.big {
  font-size: 1.4rem;
  font-weight: 700;
}

.muted {
  color: var(--muted);
}

.button {
  display: inline-block;
  min-height: 2.75rem;
  padding: 0.6rem 1rem;
  border: 1px solid var(--line);
  border-radius: 0.5rem;
  font: inherit;
  color: inherit;
  background: var(--card);
  cursor: pointer;
}

.primary,
nav .button[aria-current] {
  border-color: transparent;
  color: var(--on-accent);
  background: var(--accent);
}

a.button:not(.primary, [aria-current]) {
  color: inherit;
}

a.button {
  text-decoration: none;
}

td select {
  width: 5rem;
}

.no-alarm {
  font-weight: 400;
  color: var(--muted);
}

.edited {
  display: block;
  font-weight: 400;
  color: var(--muted);
}

.delete {
  margin-top: 0.75rem;
  color: var(--error);
}

.calendar {
  display: flex;
  flex-wrap: wrap;
  gap: 0.5rem;
  margin-bottom: 0.75rem;
}

label.button {
  position: relative;
  margin-top: 0.75rem;
}

:focus-visible,
label.button:focus-within {
  outline: 3px solid var(--accent);
  outline-offset: 2px;
}

input[type='number'],
select {
  min-height: 2.75rem;
  padding: 0.5rem;
  border: 1px solid var(--muted);
  border-radius: 0.5rem;
  /* Below 16px, iPhones zoom in when a field is selected. */
  font: inherit;
  font-size: 1rem;
  color: inherit;
  background: var(--card);
}

.file {
  margin-left: 0.75rem;
  overflow-wrap: anywhere;
}

.person {
  display: block;
  margin-top: 1rem;
}

.person select {
  display: block;
  width: 100%;
  margin-top: 0.25rem;
}

.review {
  display: grid;
  justify-items: start;
  gap: 0.75rem;
  margin-top: 1rem;
  padding-top: 1rem;
  border-top: 1px solid var(--line);
}

.warning {
  padding: 0.5rem 0.75rem;
  border-radius: 0.5rem;
  background: var(--vacation);
}

.error {
  margin-top: 0.75rem;
  color: var(--error);
}

nav {
  display: flex;
  flex-wrap: wrap;
  gap: 0.5rem;
}

.card > header {
  display: flex;
  flex-wrap: wrap;
  align-items: center;
  justify-content: space-between;
  gap: 0.75rem;
  margin-bottom: 0.75rem;
}

table {
  width: 100%;
  border-collapse: collapse;
  font-variant-numeric: tabular-nums;
}

th,
td {
  padding: 0.45rem 0.35rem;
  text-align: left;
  border-bottom: 1px solid var(--line);
}

th {
  font-weight: 500;
  color: var(--muted);
}

tbody tr:last-child td {
  border-bottom: 0;
}

tbody tr:not(.Work) {
  color: var(--muted);
}

.weekend {
  background: var(--page);
}

tr[aria-current='date'] {
  box-shadow: inset 3px 0 var(--accent);
}

tr[aria-current='date'] td:first-child {
  font-weight: 700;
}

.code {
  display: inline-block;
  min-width: 2.25rem;
  padding: 0.1rem 0.4rem;
  border-radius: 0.35rem;
  text-align: center;
}

.Work .code {
  font-weight: 600;
  background: var(--shift);
}

.Vacation .code {
  color: var(--text);
  background: light-dark(#e4d9f7, #4a3a6b);
}

/* Colors of the printed shift list, by paid time. */
.code[data-minutes='240'] {
  color: #14210c;
  background: #8fbc73;
}

.code[data-minutes='360'] {
  color: #262200;
  background: #f5e100;
}

.code[data-minutes='450'] {
  color: #33170a;
  background: #f0b090;
}

.code[data-minutes='480'] {
  color: #ffffff;
  background: #0a6cb0;
}

.code[data-minutes='510'] {
  color: #ffffff;
  background: #c8102e;
}

.visually-hidden {
  position: absolute;
  width: 1px;
  height: 1px;
  overflow: hidden;
  clip-path: inset(50%);
  white-space: nowrap;
}
</style>
