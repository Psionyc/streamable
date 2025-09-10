<template>
    <div class="min-h-screen p-6 max-w-2xl mx-auto">
        <h1 class="text-2xl font-semibold text-white mb-6">Settings</h1>

        <!-- Audio Streaming Settings -->
        <div class="mb-8">
            <h2 class="text-lg font-medium text-white mb-4">Audio Streaming</h2>

            <!-- Bitrate Selection -->
            <div class="mb-6">
                <label class="block text-sm text-gray-300 mb-2">Default Bitrate</label>
                <div class="grid grid-cols-3 gap-3">
                    <button v-for="rate in bitrates" :key="rate" @click="setBitrate(rate)" :class="[
                        'py-3 rounded-lg border transition-colors',
                        selectedBitrate === rate
                            ? 'bg-cyan-500/20 border-cyan-400 text-white'
                            : 'bg-gray-800/50 border-gray-700 text-gray-300 hover:border-gray-600'
                    ]">
                        {{ rate }} kbps
                    </button>
                </div>
            </div>

            <!-- Additional Audio Settings -->
            <div class="space-y-4">
                <div>
                    <label class="flex items-center cursor-pointer">
                        <input type="checkbox" v-model="enableStereo" class="sr-only" />
                        <div :class="[
                            'w-11 h-6 flex items-center rounded-full p-1 transition-colors mr-3',
                            enableStereo ? 'bg-cyan-500' : 'bg-gray-700'
                        ]">
                            <div :class="[
                                'bg-white w-4 h-4 rounded-full shadow-md transform transition-transform',
                                enableStereo ? 'translate-x-5' : ''
                            ]"></div>
                        </div>
                        <span class="text-gray-300">Enable Stereo Audio</span>
                    </label>
                </div>

                <div>
                    <label class="flex items-center cursor-pointer">
                        <input type="checkbox" v-model="enableNoiseReduction" class="sr-only" />
                        <div :class="[
                            'w-11 h-6 flex items-center rounded-full p-1 transition-colors mr-3',
                            enableNoiseReduction ? 'bg-cyan-500' : 'bg-gray-700'
                        ]">
                            <div :class="[
                                'bg-white w-4 h-4 rounded-full shadow-md transform transition-transform',
                                enableNoiseReduction ? 'translate-x-5' : ''
                            ]"></div>
                        </div>
                        <span class="text-gray-300">Enable Noise Reduction</span>
                    </label>
                </div>
            </div>
        </div>

        <!-- Logout Button -->
        <button @click="logout"
            class="w-full py-3 bg-red-500 hover:bg-red-600 text-white font-semibold rounded-lg shadow-md transition-colors duration-200 focus:outline-none focus:ring-2 focus:ring-red-500/50">
            Logout
        </button>
    </div>

    <!-- Home FAB -->
    <Fab @click="goHome">
        <svg class="w-6 h-6 text-white" fill="none" stroke="currentColor" viewBox="0 0 24 24"
            xmlns="http://www.w3.org/2000/svg">
            <path stroke-linecap="round" stroke-linejoin="round" stroke-width="2"
                d="M3 12l2-2m0 0l7-7 7 7M5 10v10a1 1 0 001 1h3m10-11l2 2m-2-2v10a1 1 0 01-1 1h-3m-6 0a1 1 0 001-1v-4a1 1 0 011-1h2a1 1 0 011 1v4a1 1 0 001 1m-6 0h6">
            </path>
        </svg>
    </Fab>
</template>

<script setup lang="ts">
import { onMounted, ref } from 'vue'
import { useRouter } from 'vue-router'
import Fab from '../components/Fab.vue'
import { invoke } from '@tauri-apps/api/core'

const router = useRouter()

// Audio settings
const bitrates = [64, 96, 128]
const selectedBitrate = ref(96)
const enableStereo = ref(true)
const enableNoiseReduction = ref(true)

function setBitrate(rate: number) {
    selectedBitrate.value = rate
}


function logout() {
    // TODO: Implement actual logout logic

    router.push('/auth')
}

function goHome() {
    router.push('/')
}
</script>

<style scoped></style>