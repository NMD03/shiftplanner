<script setup lang="ts">
import { alarmForm, leadMinutes, MAX_MINUTES } from '../services/preferences';

// Read once: the section must not close while the user is still typing.
const initiallyOpen = leadMinutes.value === null;
</script>

<template>
  <details class="card" :open="initiallyOpen">
    <summary>
      <strong>Alarm</strong>
      <span class="muted">
        {{ leadMinutes === null ? 'Not set up yet' : `${leadMinutes} min before each shift` }}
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

    <p class="muted">
      <template v-if="leadMinutes === null">
        Enter whole minutes from 0 to {{ MAX_MINUTES }} in every field to see your wake-up times.
      </template>
      <template v-else>Wake-up times are only shown here. No alarm is set on your phone.</template>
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

.fields input {
  width: 100%;
  margin-top: 0.25rem;
}
</style>
