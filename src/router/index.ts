import { createWebHashHistory, createRouter } from "vue-router";

import IndexView from "@/views/index.vue";
import Terminal from "@/components/terminal/index.vue";
import Server from "@/views/server.vue";
import About from "@/views/about.vue";
import Status from "@/views/status/index.vue";
import Home from "@/views/home/index.vue";
import Setting from "@/views/setting.vue";

const router = createRouter({
    history: createWebHashHistory(import.meta.env.BASE_URL),
    routes: [
        {
            path: "/",
            name: "index",
            component: IndexView,
            children: [
                {
                    path: "/",
                    name: "home",
                    component: Home,
                },
                {
                    path: "/status",
                    name: "status",
                    component: Status,
                },
                {
                    path: "/server",
                    name: "server",
                    component: Server,
                },
                {
                    path: "/terminal",
                    name: "terminal",
                    component: Terminal,
                },
                {
                    path: "/setting",
                    name: "setting",
                    component: Setting,
                },
                {
                    path: "/about",
                    name: "about",
                    component: About,
                },
            ],
        },
    ],
});

export default router;
