<script setup lang="ts">
import { alarmForm, leadMinutes, MAX_MINUTES, noAlarmFromMinutes } from '../services/preferences';
import { hasShortcuts } from '../services/shortcuts';
import { dayOptions } from '../services/wasm';

const shifts = dayOptions().flatMap(([code, assignment]) =>
  assignment.type === 'Work' ? [{ code, ...assignment }] : [],
);

function startsLate(startMinutes: number): boolean {
  return noAlarmFromMinutes.value !== undefined && startMinutes >= noAlarmFromMinutes.value;
}

// Read once: the section must not close while the user is still typing.
const initiallyOpen = leadMinutes.value === null;
</script>

<template>
  <details class="card" :open="initiallyOpen">
    <summary>
      <strong>Alarm</strong>
      <span class="muted">
        {{ leadMinutes === null ? 'Not set up yet' : `${leadMinutes} min before the shift` }}{{ alarmForm.no_alarm_from ? `, none from ${alarmForm.no_alarm_from}` : '' }}
      </span>
    </summary>

    <fieldset class="modes">
      <legend class="visually-hidden">How do you want to set the alarm?</legend>
      <label><input v-model="alarmForm.mode" type="radio" value="parts" /> Separate times</label>
      <label><input v-model="alarmForm.mode" type="radio" value="total" /> One total time</label>
    </fieldset>

    <div v-if="alarmForm.mode === 'parts'" class="fields">
      <label>
        Getting ready
        <input v-model="alarmForm.preparation_minutes" type="number" min="0" :max="MAX_MINUTES" placeholder="min" />
      </label>
      <label>
        Commute
        <input v-model="alarmForm.commute_minutes" type="number" min="0" :max="MAX_MINUTES" placeholder="min" />
      </label>
      <label>
        Buffer
        <input v-model="alarmForm.buffer_minutes" type="number" min="0" :max="MAX_MINUTES" placeholder="min" />
      </label>
    </div>
    <div v-else class="fields">
      <label>
        Minutes before the shift
        <input v-model="alarmForm.total_minutes" type="number" min="0" :max="MAX_MINUTES" placeholder="min" />
      </label>
    </div>

    <h3>Shifts without an alarm</h3>
    <label class="limit">
      Starting at or after
      <input v-model="alarmForm.no_alarm_from" type="time" />
    </label>
    <button v-if="alarmForm.no_alarm_from" type="button" class="button" @click="alarmForm.no_alarm_from = ''">
      Remove time limit
    </button>

    <fieldset class="codes">
      <legend>And always these shifts</legend>
      <label v-for="shift in shifts" :key="shift.code">
        <input v-if="startsLate(shift.start_minutes)" type="checkbox" checked disabled />
        <input v-else v-model="alarmForm.no_alarm_codes" type="checkbox" :value="shift.code" />
        <span class="code" :data-minutes="shift.paid_minutes">{{ shift.code }}</span>
      </label>
    </fieldset>

    <p class="muted">
      <template v-if="leadMinutes === null">
        Enter whole minutes from 0 to {{ MAX_MINUTES }} in every field to see your wake-up times.
      </template>
      <template v-else-if="hasShortcuts">
        Changes here only reach your iPhone when you set your alarms again below.
      </template>
      <template v-else>
        Wake-up times are only shown here. To set alarms, open this page on your iPhone.
      </template>
    </p>
  </details>
</template>

<style scoped>
summary {
  display: flex;
  flex-wrap: wrap;
  justify-content: space-between;
  gap: 0.25rem 1rem;
  cursor: pointer;
}

summary::after {
  content: 'Change';
  color: var(--accent);
}

details[open] summary::after {
  content: 'Close';
}

summary .muted {
  flex: 1;
}

.modes {
  display: flex;
  flex-wrap: wrap;
  gap: 0.5rem 1.5rem;
  margin: 1rem 0;
  padding: 0;
  border: 0;
}

.fields {
  display: grid;
  grid-template-columns: repeat(auto-fit, minmax(5.5rem, 1fr));
  align-items: end;
  gap: 0.75rem;
  margin-bottom: 0.75rem;
}

h3 {
  margin-top: 1.25rem;
}

.limit {
  display: inline-block;
  margin: 0.5rem 0.75rem 0.5rem 0;
}

.limit input {
  display: block;
  min-width: 8rem;
  min-height: 2.75rem;
  margin-top: 0.25rem;
  padding: 0.5rem;
  border: 1px solid var(--muted);
  border-radius: 0.5rem;
  font: inherit;
  color: inherit;
  background: var(--card);
}

.codes {
  display: grid;
  grid-template-columns: repeat(auto-fill, minmax(4.5rem, 1fr));
  gap: 0.25rem 0.5rem;
  margin: 0.5rem 0 0.75rem;
  padding: 0;
  border: 0;
}

.codes label {
  display: flex;
  align-items: center;
  gap: 0.35rem;
  min-height: 2.25rem;
}

.fields input {
  width: 100%;
  margin-top: 0.25rem;
}
</style>
