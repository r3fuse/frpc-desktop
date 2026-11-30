<script setup lang="ts">
import { onMounted, ref, watch } from "vue";
import { enable, isEnabled, disable } from "@tauri-apps/plugin-autostart";
import {
    checkHideWhenWindowCloseIsEnabled,
    openDataDir,
    switchAutoConnect,
    switchHideWhenWindowClose,
} from "@/hooks/useTauri";

const isAutoStart = ref<boolean>(false);
const init = ref<boolean>(false);

const isAutoConnect = ref<boolean>(false);

const hideWhenClose = ref<boolean>(true);

watch(isAutoStart, async (newValue) => {
    if (!init.value) return;
    try {
        newValue ? await enable() : await disable();
    } catch (error) {
        isAutoStart.value = await isEnabled();
    }
});

onMounted(async () => {
    try {
        isAutoStart.value = await isEnabled();
        hideWhenClose.value = await checkHideWhenWindowCloseIsEnabled();
    } catch (error) {
        console.log(error);
    } finally {
        init.value = true;
    }
});
</script>

<template>
    <div class="setting">
        <el-card>
            <template #header>
                <div class="title">
                    <PhGear :size="20" />
                    设置
                </div>
            </template>
            <el-row :gutter="10">
                <el-col :span="6">
                    <div>开机自启：<el-switch v-model="isAutoStart" /></div>
                </el-col>
                <el-col :span="6">
                    <div>
                        自动连接：<el-switch v-model="isAutoConnect" @change="switchAutoConnect" />
                    </div>
                </el-col>
                <el-col :span="6">
                    <el-button type="primary" @click="openDataDir">
                        <PhFolderOpen :size="16" />
                        <p>打开数据文件夹</p>
                    </el-button>
                </el-col>
                <el-col>
                    <label>关闭时最小化：</label>
                    <el-switch v-model="hideWhenClose" @change="switchHideWhenWindowClose" />
                </el-col>
            </el-row>
        </el-card>
    </div>
</template>

<style scoped lang="scss">
* {
    -webkit-user-select: none;
    user-select: none;
}
.setting {
    padding: 2rem 1rem;
    .title {
        display: flex;
        align-items: center;
    }
}
</style>
