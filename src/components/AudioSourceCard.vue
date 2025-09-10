<template>
  <div class="relative aspect-[9/16] w-24 sm:w-28 md:w-32 rounded-xl bg-gray-800/80 hover:bg-gray-800 transition-colors duration-200 p-3 flex flex-col gap-3 text-white">
    <select v-model="selectedDeviceId" class="bg-gray-900/60 text-sm rounded-lg p-2 outline-none text-white border border-white/10">
      <option v-for="d in audioInputs" :key="d.deviceId" :value="d.deviceId">
        {{ d.label || fallbackLabel(d) }}
      </option>
    </select>

    <div class="flex-1 flex items-center justify-center">
      <!-- Vertical gain slider (TikTok blue) -->
      <input
        type="range"
        min="0"
        max="3"
        step="0.01"
        v-model.number="gainValue"
        class="vertical-range tiktok-blue"
        orient="vertical"
      />
    </div>

    <!-- Remove button at bottom -->
    <button @click="$emit('remove')" class="py-1.5 text-xs rounded-md text-white bg-gray-700 hover:bg-gray-600">
      Remove
    </button>
  </div>
</template>

<script setup lang="ts">
import { ref, onMounted, onBeforeUnmount, watch } from 'vue'

defineEmits(['remove'])

const audioInputs = ref<MediaDeviceInfo[]>([])
const selectedDeviceId = ref<string>('')
const gainValue = ref<number>(1)

let mediaStream: MediaStream | null = null
let audioCtx: AudioContext | null = null
let sourceNode: MediaStreamAudioSourceNode | null = null
let gainNode: GainNode | null = null

function fallbackLabel(d: MediaDeviceInfo) {
  const idx = audioInputs.value.findIndex(x => x.deviceId === d.deviceId)
  return `Microphone ${idx + 1}`
}

async function refreshDevices() {
  try {
    const devices = await navigator.mediaDevices.enumerateDevices()
    audioInputs.value = devices.filter(d => d.kind === 'audioinput')
    if (!selectedDeviceId.value && audioInputs.value.length > 0) {
      selectedDeviceId.value = audioInputs.value[0].deviceId
    }
  } catch (e) {
    console.error(e)
  }
}

async function startStream() {
  try {
    const constraints: MediaStreamConstraints = {
      audio: selectedDeviceId.value ? { deviceId: { exact: selectedDeviceId.value } } : true,
      video: false
    }
    mediaStream = await navigator.mediaDevices.getUserMedia(constraints)

    audioCtx = new (window.AudioContext || (window as any).webkitAudioContext)()
    sourceNode = audioCtx.createMediaStreamSource(mediaStream)
    gainNode = audioCtx.createGain()
    gainNode.gain.value = gainValue.value
    sourceNode.connect(gainNode)
    // Intentionally not connecting to destination; requirement is start/stop and gain control only

    await refreshDevices()
  } catch (err) {
    console.error('start stream error', err)
    await stopStream()
  }
}

async function stopStream() {
  try {
    if (mediaStream) {
      mediaStream.getTracks().forEach(t => t.stop())
      mediaStream = null
    }
    if (sourceNode) { try { sourceNode.disconnect() } catch {} ; sourceNode = null }
    if (gainNode) { try { gainNode.disconnect() } catch {} ; gainNode = null }
    if (audioCtx) { try { await audioCtx.close() } catch {} ; audioCtx = null }
  } catch {}
}

watch(gainValue, v => {
  if (gainNode) gainNode.gain.value = v
})

onMounted(() => {
  refreshDevices()
  startStream()
})

onBeforeUnmount(() => {
  stopStream()
})
</script>

<style scoped>
/* Vertical slider styling using TikTok blue (#25F4EE) */
.vertical-range {
  writing-mode: bt-lr; /* Firefox */
  -webkit-appearance: slider-vertical; /* WebKit */
  width: 0.75rem; /* ~w-3 */
  height: 8rem; /* ~h-32 */
  background: transparent;
  cursor: pointer;
  accent-color: #25F4EE; /* broad browser support */
}

.vertical-range::-webkit-slider-runnable-track {
  width: 4px;
  background: #25F4EE;
  border-radius: 9999px;
}

.vertical-range::-webkit-slider-thumb {
  -webkit-appearance: none;
  width: 14px;
  height: 14px;
  background: #ffffff;
  border-radius: 9999px;
  border: 2px solid #25F4EE;
  /* center the thumb on the 4px track */
  margin-left: -5px;
}

/* Firefox */
.vertical-range::-moz-range-track {
  width: 4px;
  background: #25F4EE;
  border-radius: 9999px;
}

.vertical-range::-moz-range-thumb {
  width: 14px;
  height: 14px;
  background: #ffffff;
  border: 2px solid #25F4EE;
  border-radius: 9999px;
}
</style>