<script setup lang="ts">
import { computed, ref, shallowRef } from 'vue';
import { readBackup, saveBackup, type Backup } from '../services/backup';
import { alarmForm } from '../services/preferences';
import { saveMonths, type SavedMonths } from '../services/storage';
import { errorMessage } from '../services/wasm';

const props = defineProps<{ months: SavedMonths; formatMonth: (key: string) => string }>();
const emit = defineEmits<{ loaded: [months: SavedMonths] }>();

/** Read from a file, but not applied until the user confirms. */
const backup = shallowRef<Backup | null>(null);
const message = ref('');
const error = ref('');

const keys = computed(() => Object.keys(backup.value?.months ?? {}).sort());
const replaces = computed(() => keys.value.some((key) => props.months[key]));

async function onSave() {
  message.value = '';
  error.value = '';
  try {
    await saveBackup();
  } catch (e) {
    error.value = errorMessage(e);
  }
}

async function onFile(event: Event) {
  const input = event.target as HTMLInputElement;
  const file = input.files?.[0];
  if (!file) return;

  backup.value = null;
  message.value = '';
  error.value = '';
  try {
    backup.value = readBackup(await file.text());
  } catch (e) {
    error.value = errorMessage(e);
  }
  // Otherwise choosing the same file again would not trigger a change.
  input.value = '';
}

function onLoad() {
  if (!backup.value) return;

  try {
    const months = saveMonths(backup.value.months);
    if (backup.value.alarm) Object.assign(alarmForm, backup.value.alarm);
    backup.value = null;
    message.value = '✓ The backup is loaded.';
    emit('loaded', months);
  } catch (e) {
    error.value = errorMessage(e);
  }
}
</script>

<template>
  <section class="card" aria-labelledby="backup-title">
    <h2 id="backup-title">Backup</h2>
    <p class="muted">
      Saves all months and your alarm times to a file. It contains your colleagues' names and shifts, so
      do not share it.
    </p>
    <div class="actions">
      <button v-if="Object.keys(months).length" type="button" class="button" @click="onSave">
        Save backup
      </button>
      <label class="button">
        Load backup
        <input class="visually-hidden" type="file" accept=".json,application/json" @change="onFile" />
      </label>
    </div>

    <div v-if="backup" class="review">
      <p>Backup from {{ new Date(backup.created).toLocaleString() }}:</p>
      <ul>
        <li v-for="key in keys" :key="key">
          {{ formatMonth(key) }}<strong v-if="months[key]"> – replaces the saved month</strong>
        </li>
        <li v-if="backup.alarm">Alarm times<strong> – replace your current ones</strong></li>
      </ul>
      <p v-if="replaces" class="warning">
        Changes you made to the replaced months after this backup are lost. Other months are kept.
      </p>
      <div class="actions">
        <button type="button" class="button primary" @click="onLoad">Load this backup</button>
        <button type="button" class="button" @click="backup = null">Cancel</button>
      </div>
    </div>

    <p v-if="message" role="status">{{ message }}</p>
    <p v-if="error" class="error" role="alert">{{ error }}</p>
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

label.button {
  margin-top: 0;
}
</style>
