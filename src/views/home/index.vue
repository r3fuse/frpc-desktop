<script setup lang="ts">
import {
    checkAppAutoConnectIsEnanled,
    startFRP,
    stopFRP,
    switchAutoConnect,
} from "@/hooks/useTauri";
import { useStatusStore } from "@/store/statusStore";
import { useConfigStore } from "@/store/configStore";
import { ref, watch, onMounted } from "vue";
import { ElMessage } from "element-plus";
import { useRouter } from "vue-router";

import { enable, isEnabled, disable } from "@tauri-apps/plugin-autostart";
import { openDataDir } from "@/hooks/useTauri";

const statusStore = useStatusStore();
const configStore = useConfigStore();
const router = useRouter();
const isShowToken = ref<boolean>(false);

const isAutoStart = ref<boolean>(false);
const init = ref<boolean>(false);

const isAutoConnect = ref<boolean>(false);

async function checkIsAutoConnect() {
    isAutoConnect.value = await checkAppAutoConnectIsEnanled();
}

async function switchAuto() {
    await switchAutoConnect();
}

watch(isAutoStart, async (newValue) => {
    if (!init.value) return;
    try {
        newValue ? await enable() : await disable();
    } catch (error) {
        isAutoStart.value = await isEnabled();
    }
});

async function start() {
    await startFRP();
    statusStore.changeWork();
}

async function stop() {
    await stopFRP();
    statusStore.changeWork();
}

async function copyClick(str: any) {
    try {
        await navigator.clipboard.writeText(str);
        ElMessage({
            type: "success",
            message: "复制成功",
            placement: "bottom",
            duration: 1500,
            plain: true,
            offset: 46,
        });
        console.log(document.querySelectorAll(".el-message"));
    } catch (error) {
        ElMessage.error("复制失败");
        console.log(error);
    }
}

onMounted(async () => {
    try {
        await checkIsAutoConnect();
        isAutoStart.value = await isEnabled();
    } catch (error) {
        console.log(error);
    } finally {
        init.value = true;
    }
});
</script>

<template>
    <div class="home">
        <div class="background">
            <el-card
                v-for="_value in 10"
                class="emptyCard"
                style="width: 480px"
                shadow="hover"
            ></el-card>
        </div>
        <div class="statusContorller">
            <div class="left">
                <div class="card-header">
                    <PhPlugsConnected
                        :size="64"
                        color="#409eff"
                        weight="duotone"
                        v-if="statusStore.isWork"
                    />
                    <PhPlugs :size="64" color=" #aaa" weight="duotone" v-else />
                    <div>
                        <h1>Frpc-desktop</h1>
                        <p>轻松管理你的FRP服务</p>
                    </div>
                </div>
            </div>
            <div class="right">
                <div>
                    <el-button type="primary" :disabled="!statusStore.isWork" @click="stop"
                        ><PhStop :size="16" weight="duotone" />停止</el-button
                    >
                    <el-button type="primary" :disabled="statusStore.isWork" @click="start"
                        ><PhPlay :size="16" weight="duotone" />启动</el-button
                    >
                </div>
            </div>
        </div>
        <div class="main">
            <el-row :gutter="10">
                <el-col :xs="24" :sm="7" :lg="10">
                    <el-card shadow="hover" @click="router.push('/status')" style="cursor: pointer">
                        <el-statistic
                            :value="
                                configStore.config.proxies?.filter((item) => item.enabled == true)
                                    .length || 0
                            "
                            :precision="0"
                            value-style="font-size: 1.8rem;"
                        >
                            <template #suffix>
                                <span style="font-size: small"
                                    >/{{ configStore.config.proxies?.length || 0 }}</span
                                >
                            </template>
                            <template #title>
                                <div class="title">
                                    <div><PhCloud weight="duotone" /> 代理</div>
                                </div>
                            </template>
                        </el-statistic>
                        <div class="statistic-footer">
                            <div class="footer-item">
                                <!-- <span>6 Core/6 Threads - 4.0 Ghz</span> -->
                                <span>已启用代理/代理总数</span>
                            </div>
                        </div>
                    </el-card>
                </el-col>
                <el-col :xs="24" :sm="2" :lg="2"></el-col>
                <el-col :xs="24" :sm="15" :lg="12">
                    <el-card style="width: 100%" shadow="hover" class="serverBaseInfo">
                        <el-descriptions
                            class="margin-top"
                            title="服务器基本信息"
                            :column="1"
                            border
                            label-width="160"
                        >
                            <template #extra>
                                <div
                                    style="
                                        width: 1rem;
                                        text-align: right;
                                        line-height: 16px;
                                        cursor: pointer;
                                    "
                                    @click="router.push('/server')"
                                >
                                    <PhWrench :size="16" weight="duotone" />
                                </div>
                            </template>
                            <el-descriptions-item>
                                <template #label>
                                    <div class="cell-item">
                                        <el-icon size="16"
                                            ><PhHardDrives weight="duotone"
                                        /></el-icon>
                                        服务器地址:
                                    </div>
                                </template>
                                <div>
                                    <el-text class="value" truncated>
                                        {{ configStore.config.serverAddr }}
                                        <el-icon
                                            style="cursor: pointer"
                                            @click="copyClick(configStore.config.serverAddr)"
                                        >
                                            <PhCopySimple weight="duotone" />
                                        </el-icon>
                                    </el-text>
                                </div>
                            </el-descriptions-item>
                            <el-descriptions-item>
                                <template #label>
                                    <div class="cell-item">
                                        <el-icon size="16">
                                            <PhLink weight="duotone" />
                                        </el-icon>
                                        服务器端口:
                                    </div>
                                </template>
                                <div>
                                    {{ configStore.config.serverPort }}
                                    <el-icon
                                        style="cursor: pointer"
                                        @click="copyClick(configStore.config.serverPort)"
                                    >
                                        <PhCopySimple :size="16" weight="duotone" />
                                    </el-icon>
                                </div>
                            </el-descriptions-item>
                            <el-descriptions-item>
                                <template #label>
                                    <div class="cell-item">
                                        <el-icon size="16">
                                            <PhFingerprint weight="duotone" />
                                        </el-icon>
                                        认证方式:
                                    </div>
                                </template>
                                <el-tag type="info" size="small">{{
                                    configStore.config.auth?.method || "无"
                                }}</el-tag>
                            </el-descriptions-item>
                            <el-descriptions-item>
                                <template #label>
                                    <div class="cell-item">
                                        <el-icon size="16">
                                            <PhPassword weight="duotone" />
                                        </el-icon>
                                        密钥:
                                    </div>
                                </template>

                                <div @click="isShowToken = !isShowToken">
                                    <el-text class="value" truncated v-show="isShowToken">
                                        {{ configStore.config.auth?.token || "" }}
                                    </el-text>
                                    <el-text class="value" truncated v-show="!isShowToken">
                                        *******
                                    </el-text>
                                </div>
                            </el-descriptions-item>
                        </el-descriptions>
                    </el-card>
                </el-col>
            </el-row>
        </div>

        <div class="setting">
            <el-card>
                <div class="setting-main">
                    <div>开机自启：<el-switch v-model="isAutoStart" /></div>
                    <div>自动连接：<el-switch v-model="isAutoConnect" @change="switchAuto" /></div>
                    <el-button type="primary" size="small" @click="openDataDir">
                        <PhFolderOpen :size="16" />
                        <p>打开数据文件夹</p>
                    </el-button>
                </div>
            </el-card>
        </div>
    </div>
</template>

<style lang="scss" scoped>
@use "sass:math";
* {
    -webkit-user-select: none;
    user-select: none;
}
.home {
    display: flex;
    flex-direction: column;
    height: 100%;
    gap: 1rem;
    padding: 0 0.4rem;
    overflow: hidden;
    .background {
        position: absolute;
        inset: 0;
        overflow: hidden;
        pointer-events: none;
        .emptyCard {
            pointer-events: auto;
        }
    }

    @for $i from 1 through 10 {
        .emptyCard:nth-child(#{$i}) {
            $gray: math.random(20) + 235;
            $angle: math.random(360);
            // height: (math.random(300) + 100) * 1px;
            height: (math.random(40) + 10) * 1%;
            transform: rotate($i * math.random(30) * 1deg);
            position: absolute;
            top: math.random(2) + 30 * 1%;
            left: math.random(60) * 1% + 2%;
            background: linear-gradient(#{$angle}deg, rgb($gray, $gray, $gray), #fff);
        }
    }

    .title {
        display: flex;
        align-items: center;
        margin: 0.4rem 0;
        div {
            font-size: medium;
            display: flex;
            align-content: center;
            font-weight: bold;
        }
    }

    .statusContorller {
        position: relative;
        display: flex;
        align-content: center;
        justify-content: space-between;
        margin: 6rem 0 0 0;

        .left {
            .card-header {
                display: flex;
                align-items: center;
                gap: 1rem;
                padding-left: 3rem;

                h1 {
                    margin: 0;
                }

                p {
                    margin: 4px;
                    text-align: center;
                }
            }
        }

        .right {
            height: 100%;
            display: flex;
            flex-direction: row;
            flex-direction: column;
            align-items: center;
            gap: 0.4rem;
            padding-right: 2rem;

            div {
                height: 100%;
                display: flex;
                align-items: center;
            }
        }
    }

    .footer-item {
        font-size: small;
        color: #838383;
    }

    .main {
        margin: 2rem;
        position: relative;

        .value {
            width: 90%;
            max-width: 90%;
            overflow: hidden;
        }
    }

    .cell-item {
        display: flex;
        align-items: center;
    }

    .serverBaseInfo {
        transform: rotate(math.random(8) * 1deg);
    }
    .setting {
        position: absolute;
        bottom: 1rem;
        right: 1rem;
        display: flex;
        font-size: small;

        .setting-main {
            display: flex;
            align-items: center;
            gap: 1rem;
            height: 1rem;
        }
    }
}
</style>
