<template>
    <div class="p-6 max-w-md mx-auto mt-[100px]">
        <form @submit.prevent="onSubmit" class="space-y-5">
            <div>
                <label class="block text-sm text-gray-300 mb-1" for="email">Email</label>
                <input id="email" type="email" v-model="email" required autocomplete="username"
                    placeholder="you@example.com"
                    class="w-full rounded-lg bg-white/5 border border-white/10 px-3 py-3 text-white placeholder-gray-400 focus:outline-none focus:ring-2 focus:ring-cyan-400/50" />
            </div>

            <div>
                <label class="block text-sm text-gray-300 mb-1" for="password">Password</label>
                <input id="password" type="password" v-model="password" required autocomplete="current-password"
                    placeholder="••••••••"
                    class="w-full rounded-lg bg-white/5 border border-white/10 px-3 py-3 text-white placeholder-gray-400 focus:outline-none focus:ring-2 focus:ring-cyan-400/50" />
            </div>

            <div v-if="mode === 'signup'">
                <label class="block text-sm text-gray-300 mb-1" for="confirm">Confirm password</label>
                <input id="confirm" type="password" v-model="confirmPassword" required autocomplete="new-password"
                    placeholder="••••••••"
                    class="w-full rounded-lg bg-white/5 border border-white/10 px-3 py-3 text-white placeholder-gray-400 focus:outline-none focus:ring-2 focus:ring-cyan-400/50" />
            </div>

            <p v-if="error" class="text-xs text-red-400">{{ error }}</p>

            <!-- Submit button using the same design as index.vue -->
            <button type="submit"
                class="w-full py-3 bg-gradient-to-r from-cyan-400 to-blue-600 text-white font-semibold text-base rounded-lg shadow-md hover:shadow-lg transition-colors duration-200 focus:outline-none focus:ring-2 focus:ring-cyan-400/50 inline-flex items-center justify-center">
                {{ mode === 'login' ? 'Log in' : 'Sign up' }}
            </button>
        </form>

        <!-- Toggle between Login and Signup -->
        <div class="mt-5 flex items-center justify-center gap-3 text-sm">
            <button class="px-3 py-1 rounded-md"
                :class="mode === 'login' ? 'text-white bg-white/10' : 'text-gray-400 hover:text-gray-200'"
                @click="mode = 'login'">
                Login
            </button>
            <span class="text-gray-600">•</span>
            <button class="px-3 py-1 rounded-md"
                :class="mode === 'signup' ? 'text-white bg-white/10' : 'text-gray-400 hover:text-gray-200'"
                @click="mode = 'signup'">
                Signup
            </button>
        </div>
    </div>
</template>

<script setup lang="ts">
import { ref } from 'vue'

const mode = ref<'login' | 'signup'>('login')
const email = ref('')
const password = ref('')
const confirmPassword = ref('')
const error = ref('')

function onSubmit() {
    error.value = ''
    if (mode.value === 'signup' && password.value !== confirmPassword.value) {
        error.value = 'Passwords do not match.'
        return
    }
    // TODO: Hook up to backend auth if required.
    // For now, basic form submission placeholder.
    console.log(mode.value, { email: email.value })
}
</script>

<style scoped></style>