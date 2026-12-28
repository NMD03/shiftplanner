<script setup lang="ts">
import { computed, ref } from 'vue';
import { alarmPreferences } from '../services/preferences';
import { alarmLink, type Alarm } from '../services/shortcuts';
import type { SavedMonths } from '../services/storage';
import { alarmTimes } from '../services/wasm';

const props = defineProps<{ months: SavedMonths; now: Date; formatDate: (date: string) => string }>();

const KEY = 'sent-alarms';

/** What was handed to the Shortcut last time. The page cannot see whether the Shortcut succeeded. */
const sent = ref<Alarm[] | null>(JSON.parse(localStorage.getItem(KEY) ?? 'null'));

function isUpcoming(alarm: Alarm): boolean {
  return new Date(alarm.due) > props.now;
}

/** From all saved months, because the Shortcut replaces every alarm. */
const alarms = computed<Alarm[]>(() => {
  const preferences = alarmPreferences.value;
  if (!preferences) return [];

  return Object.keys(props.months)
    .sort()
    .flatMap((key) => {
      const { schedule } = props.months[key];
      return alarmTimes(schedule, preferences).flatMap((due, index) =>
        due ? [{ title: `Shift ${schedule.days[index].code}`, due }] : [],
      );
    })
    .filter(isUpcoming);
});

const sentUpcoming = computed(() => (sent.value ?? []).filter(isUpcoming));
const isCurrent = computed(
  () => JSON.stringify(sentUpcoming.value) === JSON.stringify(alarms.value),
);

function remember(list: Alarm[]) {
  sent.value = list;
  localStorage.setItem(KEY, JSON.stringify(list));
}
</script>

<template>
  <section class="card" aria-labelledby="set-alarms-title">
    <h2 id="set-alarms-title">Alarms on this iPhone</h2>

    <p v-if="!alarmPreferences">Set up your alarm times above first.</p>
    <template v-else>
      <p v-if="alarms.length">
        {{ alarms.length }} upcoming, the last one on
        {{ formatDate(alarms[alarms.length - 1].due.slice(0, 10)) }}.
      </p>
      <p v-else>Your saved months have no upcoming alarms.</p>

      <p v-if="alarms.length && !sentUpcoming.length" role="status">
        These alarms are not set on your iPhone yet.
      </p>
      <p v-else-if="alarms.length && isCurrent" role="status">✓ Nothing has changed since you last sent your alarms.</p>
      <p v-else-if="!isCurrent" class="warning" role="status">
        Your alarms have changed. {{ alarms.length ? 'Set them again' : 'Remove them' }}, or your iPhone
        rings at the old times.
      </p>

      <div class="actions">
        <a v-if="alarms.length" class="button primary" :href="alarmLink(alarms)" @click="remember(alarms)">
          Set {{ alarms.length }} {{ alarms.length === 1 ? 'alarm' : 'alarms' }}
        </a>
        <a class="button" :href="alarmLink([])" @click="remember([])">Remove all alarms</a>
      </div>
      <p class="muted">
        Both first delete everything in your “Shift alarms” list in Reminders. They need the Shortcut
        “Shiftplanner Alarms”. At the end, it must report {{ alarms.length }} when you set them. Keep your
        normal alarm on until this has worked for several days.
      </p>
    </template>
  </section>
</template>

<style scoped>
.card {
  display: grid;
  gap: 0.5rem;
}

.actions {
  display: flex;
  flex-wrap: wrap;
  gap: 0.5rem;
}
</style>
