<script setup lang="ts">
import { ref } from "vue";
import { useRoute } from "vue-router";

import FrpcStatus from "@/components/frpcStatus/index.vue";

const route = useRoute();
const isCollapse = ref(true);
function toggleIsCollapse() {
    isCollapse.value = !isCollapse.value;
}
const handleOpen = (key: string, keyPath: string[]) => {
    console.log(key, keyPath);
};
const handleClose = (key: string, keyPath: string[]) => {
    console.log(key, keyPath);
};
</script>

<template>
    <div class="side">
        <el-menu
            :default-active="route.path"
            class="el-menu"
            :collapse="isCollapse"
            @open="handleOpen"
            @close="handleClose"
            :router="true"
            popper-style="display:none"
        >
            <el-menu-item @click="toggleIsCollapse" index="">
                <el-icon :size="16"> <PhArrowsOutLineHorizontal weight="duotone" /> </el-icon>
                <!-- <template #title>
                    <PhArrowsOutLineHorizontal weight="duotone" />
                </template> -->
            </el-menu-item>
            <el-menu-item index="/">
                <el-icon :size="16"> <PhSpeedometer weight="duotone" /> </el-icon>
                <template #title>
                    <span>仪表盘</span>
                </template>
            </el-menu-item>
            <el-menu-item index="/status">
                <el-icon :size="16"> <PhSwatches weight="duotone" /> </el-icon>
                <template #title>
                    <span>代理</span>
                </template>
            </el-menu-item>
            <el-menu-item index="/server">
                <el-icon :size="16"> <PhHardDrives weight="duotone" /> </el-icon>
                <template #title>
                    <span>配置</span>
                </template>
            </el-menu-item>
            <el-menu-item index="/terminal">
                <el-icon :size="16"> <PhTerminalWindow weight="duotone" /> </el-icon>
                <template #title>
                    <span>日志</span>
                </template>
            </el-menu-item>
            <el-menu-item index="/setting">
                <el-icon :size="16"> <PhGear weight="duotone" /> </el-icon>
                <template #title>
                    <span>设置</span>
                </template>
            </el-menu-item>
            <el-menu-item index="/about">
                <el-icon :size="16"> <PhInfo weight="duotone" /> </el-icon>
                <template #title>
                    <span>关于</span>
                </template>
            </el-menu-item>
            <div class="bottomBox">
                <FrpcStatus />
            </div>
        </el-menu>
    </div>
</template>

<style lang="scss" scoped>
@use "../../assets/css/main.scss" as *;
.side {
    position: relative;
    height: 100%;
    display: flex;
    flex-direction: column;
    z-index: 9;

    .bottomBox {
        position: absolute;
        bottom: 0;
        width: 100%;
        height: fit-content;
        display: flex;
        align-items: center;
        justify-content: center;
        padding: 2rem 0;
    }
}
.btn {
    position: fixed;
    right: 0;
}
.el-menu {
    // height: 100%;
    flex: 1;
    --el-menu-bg-color: #0d0d0d0d;
    --el-menu-active-color: #5382ef;
    --el-menu-item-active-bg-color: #5382ef;

    .el-menu-item:hover {
        --el-menu-hover-bg-color: #d2d2d2cd;
    }
    .el-menu-item:focus {
        --el-menu-focus-bg-color: #5382ef;
    }
    .is-active {
        font-weight: bold;
    }
}
.el-menu:not(.el-menu--collapse) {
    width: 200px;
    min-height: 400px;
}
</style>
