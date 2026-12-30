<script setup lang="ts">
import { isPhoneOrTablet } from '../services/shortcuts';
import { needRefresh, updateServiceWorker } from '../services/updates';

defineProps<{ hasMonths: boolean }>();

const isInBrowserTab = isPhoneOrTablet && !matchMedia('(display-mode: standalone)').matches;
</script>

<template>
  <section v-if="needRefresh" class="card update" role="status">
    <p>A new version of the app is available.</p>
    <button type="button" class="button primary" @click="updateServiceWorker()">Reload</button>
  </section>

  <section v-if="isInBrowserTab" class="warning" aria-labelledby="install-title">
    <h2 id="install-title">Use the app from your home screen</h2>
    <p>
      Safari can delete your saved months if you do not open this page for 7 days. Tap
      <strong>Share</strong>, then <strong>Add to Home Screen</strong>, and always open the app there.
    </p>
    <p v-if="hasMonths">
      The app there starts empty: save a backup at the bottom of this page first, then load it there.
    </p>
  </section>
</template>

<style scoped>
.update {
  display: flex;
  flex-wrap: wrap;
  align-items: center;
  justify-content: space-between;
  gap: 0.75rem;
}

.warning {
  display: grid;
  gap: 0.5rem;
  padding: 0.75rem 1rem;
}
</style>
