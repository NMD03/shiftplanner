<script setup lang="ts">
import { computed, ref } from 'vue';
import type { SavedMonths } from '../services/storage';
import { statistics, type MonthlySchedule } from '../services/wasm';

const props = defineProps<{ months: SavedMonths; formatMonth: (key: string) => string }>();

/** The start of the month keys to include: '' for all, '2027' for a year, '2027-01' for a month. */
const period = ref('');

const keys = computed(() => Object.keys(props.months).sort());
const years = computed(() => [...new Set(keys.value.map((key) => key.slice(0, 4)))]);
const included = computed(() => {
  const matching = keys.value.filter((key) => key.startsWith(period.value));
  // The chosen month may have been deleted.
  return matching.length ? matching : keys.value;
});

const people = computed(() => {
  const schedules = new Map<string, MonthlySchedule[]>();
  const own = new Set<string>();

  for (const key of included.value) {
    const month = props.months[key];
    own.add(month.label);
    for (const person of month.team ?? [month]) {
      schedules.set(person.label, [...(schedules.get(person.label) ?? []), person.schedule]);
    }
  }

  return [...schedules].map(([label, list]) => ({
    label,
    isOwn: own.has(label),
    months: list.length,
    totalMissing: list.some((schedule) => schedule.hours?.total_missing),
    ...statistics(list),
  }));
});

/** Every code that somebody has, in the order of the printed list's groups. */
const codes = computed(() => {
  const minutes = new Map(
    people.value.flatMap((person) => person.codes.map((c) => [c.code, c.paid_minutes] as const)),
  );
  return [...minutes]
    .map(([code, paid_minutes]) => ({ code, paid_minutes }))
    .sort((a, b) => a.paid_minutes - b.paid_minutes || a.code.localeCompare(b.code));
});

const withoutTeam = computed(() => included.value.filter((key) => !props.months[key].team));

const withoutTarget = computed(() =>
  included.value.filter((key) => {
    const month = props.months[key];
    return !(month.team ?? [month]).some((person) => person.schedule.hours);
  }),
);
const isPartial = computed(() =>
  people.value.some((p) => p.months_with_target > 0 && p.months_with_target < p.months),
);

function formatDifference(minutes: number): string {
  if (minutes === 0) return 'exact';
  return `${formatHours(Math.abs(minutes))} ${minutes > 0 ? 'more' : 'less'}`;
}

function formatHours(minutes: number): string {
  return (minutes / 60).toLocaleString(undefined, { maximumFractionDigits: 1 });
}
</script>

<template>
  <section class="card" aria-labelledby="statistics-title">
    <header>
      <h2 id="statistics-title">Statistics</h2>
      <label>
        Period
        <select v-model="period">
          <option value="">All saved months</option>
          <option v-for="year in years" :key="year" :value="year">{{ year }}</option>
          <option v-for="key in keys" :key="key" :value="key">{{ formatMonth(key) }}</option>
        </select>
      </label>
    </header>

    <p v-if="withoutTeam.length" class="warning">
      Only your own shifts are saved for {{ withoutTeam.map(formatMonth).join(', ') }}. Import the PDF
      again to include the team.
    </p>

    <h3 id="summary-title">Overview</h3>
    <div class="scroll" role="region" aria-labelledby="summary-title" tabindex="0">
      <table>
        <thead>
          <tr>
            <th scope="col">Person</th>
            <th scope="col">Shifts</th>
            <th scope="col">Hours</th>
            <th scope="col">Weekend</th>
            <th scope="col">Vacation</th>
            <th scope="col">Days off</th>
          </tr>
        </thead>
        <tbody>
          <tr v-for="person in people" :key="person.label" class="Work" :class="{ own: person.isOwn }">
            <th scope="row">{{ person.label }}{{ person.isOwn ? ' (you)' : '' }}</th>
            <td>{{ person.shifts }}</td>
            <td>{{ formatHours(person.paid_minutes) }}</td>
            <td>{{ person.weekend_shifts }}</td>
            <td>{{ person.vacation_days }}</td>
            <td>{{ person.days_off }}</td>
          </tr>
        </tbody>
      </table>
    </div>

    <h3 id="target-title">Target hours</h3>
    <p v-if="withoutTarget.length" class="warning">
      {{ withoutTarget.map(formatMonth).join(', ') }} was saved without target hours. On the Schedule
      page, choose the PDF again, select your name and press “Replace saved month”.
    </p>
    <div class="scroll" role="region" aria-labelledby="target-title" tabindex="0">
      <table>
        <thead>
          <tr>
            <th scope="col">Person</th>
            <th scope="col">Target</th>
            <th scope="col">Actual</th>
            <th scope="col">Difference</th>
          </tr>
        </thead>
        <tbody>
          <tr v-for="person in people" :key="person.label" class="Work" :class="{ own: person.isOwn }">
            <th scope="row">{{ person.label }}{{ person.isOwn ? ' (you)' : '' }}</th>
            <template v-if="person.months_with_target">
              <td>{{ formatHours(person.target_minutes) }}</td>
              <td>{{ formatHours(person.actual_minutes) }}{{ person.totalMissing ? ' †' : '' }}</td>
              <td :class="{ more: person.actual_minutes > person.target_minutes, less: person.actual_minutes < person.target_minutes }">
                {{ formatDifference(person.actual_minutes - person.target_minutes)
                }}{{ person.months_with_target < person.months ? ' *' : '' }}
              </td>
            </template>
            <template v-else>
              <td>–</td>
              <td>–</td>
              <td>–</td>
            </template>
          </tr>
        </tbody>
      </table>
    </div>
    <p class="muted">
      The actual hours include vacation. “–” means that the PDF shows no target.
      <template v-if="people.some((person) => person.totalMissing)">
        † The PDF shows a target but no total, so the days were added up.
      </template>
      <template v-if="isPartial">* Only months with a target are counted.</template>
    </p>

    <template v-if="codes.length">
      <h3 id="codes-title">Who has which shifts</h3>
      <div class="scroll" role="region" aria-labelledby="codes-title" tabindex="0">
        <table>
          <thead>
            <tr>
              <th scope="col">Person</th>
              <th v-for="{ code, paid_minutes } in codes" :key="code" scope="col">
                <span class="code" :data-minutes="paid_minutes">{{ code }}</span>
              </th>
            </tr>
          </thead>
          <tbody>
            <tr v-for="person in people" :key="person.label" class="Work" :class="{ own: person.isOwn }">
              <th scope="row">{{ person.label }}{{ person.isOwn ? ' (you)' : '' }}</th>
              <td v-for="{ code } in codes" :key="code">
                {{ person.codes.find((c) => c.code === code)?.count ?? '–' }}
              </td>
            </tr>
          </tbody>
        </table>
      </div>
    </template>

    <p class="muted">Planned shifts from the PDF, including your own changes. Hours in the overview do not include vacation.</p>
  </section>
</template>

<style scoped>
select {
  display: block;
  margin-top: 0.25rem;
}

h3 {
  margin-top: 1rem;
}

.scroll {
  margin-bottom: 1rem;
  overflow-x: auto;
}

td,
thead th:not(:first-child) {
  text-align: center;
}

/* Names stay visible while the numbers scroll. */
th:first-child {
  position: sticky;
  left: 0;
  min-width: 6.5rem;
  overflow-wrap: break-word;
  background: var(--card);
}

tbody tr:last-child th {
  border-bottom: 0;
}

tbody th {
  color: inherit;
}

.more {
  color: var(--accent);
}

.less {
  color: var(--error);
}

.own {
  font-weight: 700;
}

.own th {
  font-weight: inherit;
}
</style>
