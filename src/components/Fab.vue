<template>
  <div class="fixed bottom-6 right-6 z-50">
    <button 
      class="w-14 h-14 rounded-full bg-gradient-to-r from-cyan-400 to-blue-600 shadow-lg flex items-center justify-center hover:shadow-xl transition-all duration-300 focus:outline-none focus:ring-2 focus:ring-cyan-400/50"
      @click="$emit('click')"
    >
      <slot></slot>
    </button>
  </div>
</template>

<script setup lang="ts">
// Define the emit for click events
const emit = defineEmits(['click'])
</script>

<style scoped>
</style>
