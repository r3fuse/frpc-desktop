<script setup lang="ts">
import { checkHideWhenWindowCloseIsEnabled } from "@/hooks/useTauri";
import { Window } from "@tauri-apps/api/window";
import { getCurrentWindow } from "@tauri-apps/api/window";

const windowName = getCurrentWindow();
const appWindow = new Window(windowName.label);

async function isClose() {
    const isHide = await checkHideWhenWindowCloseIsEnabled();
    if (isHide) {
        appWindow.hide();
    } else {
        appWindow.close();
    }
}
</script>

<template>
    <div data-tauri-drag-region class="titleBar">
        <div class="title">Frpc Desktop</div>
        <div class="controllWindow">
            <div class="titlebar-button resize" id="titlebar-minimize" @click="appWindow.minimize">
                <PhMinus :size="16" />
            </div>
            <div
                class="titlebar-button resize"
                id="titlebar-maximize"
                @click="appWindow.toggleMaximize"
            >
                <PhFrameCorners :size="16" />
            </div>
            <div class="titlebar-button" id="titlebar-close" @click="isClose">
                <PhX :size="16" />
            </div>
        </div>
    </div>
</template>

<style lang="scss" scoped>
.titleBar {
    position: sticky;
    width: 100%;
    height: 2.6rem;
    display: flex;
    align-items: center;
    justify-content: space-between;
    box-sizing: border-box;
    border-bottom: 1px solid #ccc;
    padding: 0px 0.2rem;
    background-color: rgba(255, 255, 255, 0.8);
    /* background-color: #ccc; */
    background-color: #ebeae8;
    user-select: none;
    -webkit-user-select: none;
}
.title {
    padding-left: 1rem;
    font-weight: bold;
}
.titleBar .titlebar-button {
    width: 24px;
    height: 24px;
    padding: 0 0.2rem;
    user-select: none;
    display: flex;
    align-items: center;
    justify-content: center;
    cursor: pointer;
}
.controllWindow {
    display: flex;
}
.resize:hover {
    background-color: #aaa;
}

#titlebar-close:hover {
    background-color: rgb(222, 65, 65);
}
#titlebar-close:hover svg {
    color: white;
}
</style>
