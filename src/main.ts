// import "./assets/css/main.css";
import "@/assets/css/main.scss";
import "element-plus/dist/index.css";

import { createApp } from "vue";
import { createPinia } from "pinia";
import App from "./App.vue";
import router from "./router";
import PhosphorIcons from "@phosphor-icons/vue";

const pinia = createPinia();

createApp(App).use(router).use(pinia).use(PhosphorIcons).mount("#app");
