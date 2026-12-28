<script setup lang="ts">
defineProps<{ current: 'schedule' | 'statistics' }>();
</script>

<template>
  <nav aria-label="Pages">
    <a class="button" href="#" :aria-current="current === 'schedule' ? 'page' : undefined">Schedule</a>
    <a class="button" href="#statistics" :aria-current="current === 'statistics' ? 'page' : undefined">
      Statistics
    </a>
  </nav>
</template>
