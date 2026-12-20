<script setup lang="ts">
import { onMounted } from "vue";
import { useConfigStore } from "@/store/configStore";
import { useStatusStore } from "@/store/statusStore";
import { checkAppAutoConnectIsEnanled, getConfig } from "@/hooks/useTauri";
import { frpLogsListener } from "@/hooks/useTauri";
import { startFRPChain } from "./hooks/chains";
import { defaultConfig } from "./utils/default";

const configStore = useConfigStore();
const statusStore = useStatusStore();
if (import.meta.env.PROD) {
    window.addEventListener("contextmenu", (e) => e.preventDefault(), true);
}

/**初始化configStore仓库 */
async function init_configstroe(): Promise<void> {
    let d = { ...defaultConfig };
    const configByEnd = await getConfig();
    d = {
        ...d,
        ...deepRemoveNull(configByEnd),
    };
    configStore.set_config(d);
    console.log(d);
}

function deepRemoveNull<T>(obj: T): T {
    if (Array.isArray(obj)) {
        return obj.map(deepRemoveNull) as T;
    }
    if (obj && typeof obj === "object") {
        return Object.fromEntries(
            Object.entries(obj)
                .filter(([, v]) => v !== null)
                .map(([k, v]) => [k, deepRemoveNull(v)]),
        ) as T;
    }
    return obj;
}

async function init_app() {
    const is_enabled = await checkAppAutoConnectIsEnanled();
    if (is_enabled) {
        await startFRPChain();
    }
}

function stripAnsi(str: string) {
    return str.replace(/\x1B\[[0-9;]*[mK]/g, "");
}

onMounted(async () => {
    await init_configstroe();
    await init_app();
    frpLogsListener((event) => {
        console.log("原始负载" + event.payload);
        let tempStr = stripAnsi(event.payload as string);
        console.log("tempStr" + tempStr);
        statusStore.addLogs(tempStr);
    });

    statusStore.startTime = Date.now();
});
</script>

<template>
    <div class="app">
        <!-- <Bar/> -->
        <div class="view">
            <RouterView />
        </div>
    </div>
</template>

<style scoped>
.app {
    height: 100vh;
    display: flex;
    overflow: hidden;
    border-radius: 0.6rem;
    border: 1px solid #ccc;
    box-sizing: border-box;
}
.view {
    flex: 1;
}
</style>
<style>
body {
    margin: 0;
}
:root {
    font-family: Inter, Avenir, Helvetica, Arial, sans-serif;
    font-size: 16px;
    line-height: 24px;
    font-weight: 400;

    color: #0f0f0f;
    /* background-color: rgb(59, 64, 84); */

    font-synthesis: none;
    text-rendering: optimizeLegibility;
    -webkit-font-smoothing: antialiased;
    -moz-osx-font-smoothing: grayscale;
    -webkit-text-size-adjust: 100%;
}
</style>
