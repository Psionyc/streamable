import { createMemoryHistory, createRouter } from 'vue-router'
import { Index, Auth, Stream, Settings } from "./pages"
const routes = [
    { path: '/', component: Index },
    { path: '/auth', component: Auth },
    { path: '/stream', component: Stream },
    { path: '/settings', component: Settings },


]

export const router = createRouter({
    history: createMemoryHistory(),
    routes,
})