<script setup lang="ts">
import { onMounted, ref, watch } from "vue";
import { getCurrentWindow } from "@tauri-apps/api/window";
import { AuthClientConfig, FileValueSource, type Config } from "@/types/type.ts";
import { changeServerConfigChain } from "@/hooks/chains.ts";
import { useConfigStore } from "@/store/configStore.ts";
// import { open } from "@tauri-apps/plugin-dialog";
import { defaultConfig } from "@/utils/default.ts";

// async function getConfig(): Promise<Config> {
//     return await invoke("get_config");
// }

const configStore = useConfigStore();

const config = ref<Config>({ ...defaultConfig });

const methodVaildOption = [
    { id: 1, label: "token", value: "token" },
    { id: 3, label: "无", value: "null" },
];

const transportProtocolOption = [
    { id: 1, label: "tcp", value: "tcp" },
    { id: 2, label: "kcp", value: "kcp" },
    { id: 3, label: "quic", value: "quic" },
    { id: 4, label: "websocket", value: "websocket" },
    { id: 5, label: "wss", value: "wss" },
];

const authMethod = ref("null");

// async function selectTLSFile() {
//     console.log(config.value);
//     let file = await open({
//         multiple: false,
//         directory: false,
//     });
//     if (!file) {
//         return;
//     }
//     (config.value.auth.tokenSource as FileValueSource).file.path = file;
//     console.log(config);
// }

watch(
    () => authMethod.value,
    (newVal) => {
        if (newVal == "null") {
            config.value.auth = null;
        } else {
            config.value.auth = {
                ...(defaultConfig.auth as AuthClientConfig),
                method: newVal,
                token: configStore.get_config().auth?.token ?? "",
            };
        }
    },
);

onMounted(async () => {
    const windowName = getCurrentWindow();
    config.value = { ...configStore.get_config() };
    console.log("appName", windowName.label);
    console.log(configStore.get_config().auth);
    authMethod.value = configStore.get_config().auth?.method
        ? configStore.get_config().auth!.method
        : "null";
});

//保存服务器设置
function save_server() {
    changeServerConfigChain(config.value);
}
</script>

<template>
    <div class="server">
        <h2>客户端配置</h2>
        <div class="inner">
            <!-- <span>配置服务器连接与网络行为</span> -->
            <div class="box">
                <p>服务器配置</p>
                <div class="config">
                    <div class="line">
                        <div class="address item">
                            <label for="ip">服务器地址：</label>
                            <el-input
                                v-model="config.serverAddr"
                                style="width: 340px"
                                placeholder="请输入域名或ip地址"
                                clearable
                            />
                        </div>
                        <div class="port item">
                            <label for="port">绑定端口：</label>
                            <el-input
                                type="number"
                                max="65536"
                                min="1"
                                v-model.number="config.serverPort"
                                style="width: 340px"
                                placeholder="Please input"
                            />
                        </div>
                    </div>
                    <div class="line">
                        <div class="method item">
                            <label for="method">验证方式：</label>
                            <el-select
                                v-model="authMethod"
                                placeholder="无"
                                style="max-width: 340px"
                            >
                                <el-option
                                    v-for="item in methodVaildOption"
                                    :key="item.id"
                                    :label="item.label"
                                    :value="item.value"
                                />
                            </el-select>
                        </div>
                        <div class="token item" v-if="config.auth?.method == 'token'">
                            <label for="token">token：</label>
                            <div class="tokenInput">
                                <el-input
                                    style="max-width: 340px"
                                    :disabled="!(config.auth.method == 'token')"
                                    v-model="config.auth.token"
                                    type="password"
                                    show-password
                                    placeholder="请输入token"
                                    clearable
                                />
                            </div>
                        </div>
                    </div>
                    <div class="line">
                        <div class="natHoleStunServer item">
                            <label for="natHoleStunServer">stun 服务器地址:</label>
                            <div class="tokenInput">
                                <el-input
                                    v-model="config.natHoleStunServer"
                                    type="text"
                                    style="width: 340px"
                                    placeholder="请输入stun地址"
                                    clearable
                                />
                            </div>
                        </div>
                        <!-- <el-button type="primary" @click="selectTLSFile">选择文件</el-button> -->
                    </div>
                </div>
            </div>
            <div class="box" v-if="config.transport">
                <p>网络层配置</p>
                <div class="config">
                    <div class="line">
                        <div class="protocol item">
                            <label for="method">通信协议：</label>
                            <el-select
                                v-model="config.transport!.protocol"
                                placeholder="Select"
                                style="width: 340px"
                            >
                                <el-option
                                    v-for="item in transportProtocolOption"
                                    :key="item.id"
                                    :label="item.label"
                                    :value="item.value"
                                />
                            </el-select>
                        </div>
                        <div class="dialServerTimeout item">
                            <label for="dialServerTimeout">超时时间：</label>
                            <el-input
                                v-model.number="config.transport!.dialServerTimeout"
                                type="number"
                                style="width: 340px"
                                placeholder="Please input token"
                            />
                        </div>
                    </div>
                    <div class="line">
                        <div class="poolCount item">
                            <label for="port">连接池大小：</label>
                            <el-input
                                v-model.number="config.transport!.poolCount"
                                type="number"
                                max="20"
                                min="1"
                                style="width: 340px"
                                placeholder="Please input token"
                            />
                        </div>
                    </div>
                    <div class="line">
                        <div class="tcpMux item">
                            <label for="tcpMux">多路复用</label>
                            <span>&nbsp;&nbsp;&nbsp;</span>
                            <el-switch v-model="config.transport!.tcpMux" />
                        </div>
                    </div>
                    <div class="line">
                        <div class="tcpMuxKeepaliveInterval item">
                            <label for="tcpMuxKeepaliveInterval">多路复用心跳间隔：</label>
                            <el-input
                                v-model.number="config.transport!.tcpMuxKeepaliveInterval"
                                type="number"
                                min="1"
                                style="width: 240px"
                                placeholder="Please input token"
                            />
                        </div>
                        <div class="heartbeatInterval item">
                            <label for="heartbeatInterval">心跳包间隔时间：</label>
                            <el-input
                                v-model.number="config.transport!.heartbeatInterval"
                                type="number"
                                min="1"
                                style="width: 240px"
                                placeholder="Please input token"
                            />
                        </div>
                        <div class="heartbeatTimeout item">
                            <label for="heartbeatTimeout">心跳超时时间：</label>
                            <el-input
                                v-model.number="config.transport!.heartbeatTimeout"
                                type="number"
                                min="1"
                                style="width: 240px"
                                placeholder="Please input token"
                            />
                        </div>
                    </div>
                </div>
            </div>
        </div>
        <div class="operation">
            <el-button @click="config = defaultConfig">恢复默认</el-button>
            <el-button type="primary" @click="save_server()">保存配置</el-button>
        </div>
    </div>
</template>

<style lang="scss" scoped>
@use "../assets/css/main.scss" as *;
input {
    font-size: 16px;
}
.server {
    // min-height: 100vh;
    height: 100%;
    max-height: 100%;
    // margin-top: 2rem;
    user-select: none;
    -webkit-user-select: none;
    display: flex;
    flex-direction: column;
    overflow: hidden;
    background-color: #fafcff;

    h2 {
        margin: 0;
        padding: 1rem 2rem;
        backdrop-filter: blur(2px);
        color: #303133;
        // border-bottom: 1px solid #ddd;
    }

    .inner {
        overflow: hidden;
        overflow-y: scroll;
        padding: 0rem 0rem 2rem 0;
        flex: 1;
    }

    .box {
        display: flex;
        align-content: center;
        justify-content: center;
        flex-direction: column;
        padding: 2rem 2rem 1rem 2rem;
        border-radius: 6px;
        margin: 1rem 2rem;
        box-sizing: border-box;
        // border: 0.1rem solid #cccccc;
        transition: all 300ms ease-in-out;
        box-shadow: 0 0 3px 1px #ccc;

        &:focus-within p {
            background: linear-gradient(to bottom, transparent 50%, rgba(101, 138, 241, 0.5) 50%);
            background-size: 100% 100%;
            background-repeat: no-repeat;
        }

        p {
            width: fit-content;
            font-size: 1.2rem;
            font-weight: bold;
            margin: 0;
            color: rgb(14, 13, 13);
            position: relative;
            transition: all 300ms ease-in-out;
            margin-left: 1.4rem;
            background: linear-gradient(to bottom, transparent 50%, rgba(101, 138, 241, 0.5) 50%);
            background-size: 0 100%;
            background-repeat: no-repeat;

            &::before {
                content: "";
                width: 4px;
                height: 2rem;
                background-color: rgb(205, 57, 57);
                position: absolute;
                left: -1.4rem;
                top: -6px;
                border-radius: 2px;
            }
        }

        .config {
            display: flex;
            flex-direction: column;
            // align-items: center;
            font-size: 16px;
            padding: 0.4rem 0rem;

            .line {
                display: flex;
                align-items: center;
                justify-content: left;

                // .item {
                //     width: 50%;
                // }
                .tcpMux.item {
                    display: flex;
                    flex-direction: row;
                    align-items: center;

                    .switch {
                        width: 40px;
                        height: 20px;
                        padding: 2px;
                        border: none;
                        border-radius: 14px;
                        background: #ccc;
                        cursor: pointer;

                        .dot {
                            display: block;
                            width: 16px;
                            height: 16px;
                            border-radius: 50%;
                            background: white;

                            transform: translateX(0);
                            transition: transform 200ms ease;
                        }

                        &.active {
                            background: #1e7cda;

                            .dot {
                                transform: translateX(20px);
                            }
                        }
                    }
                }
            }

            .item.item {
                margin: 0.4rem;
                display: flex;
                flex-direction: column;
                width: 50%;
            }
            .token {
                user-select: none;
                display: flex;

                .tokenInput {
                    position: relative;

                    #token {
                        width: 100%;
                    }
                }
            }
        }
    }

    .operation {
        position: sticky;
        bottom: 0;
        height: 3rem;
        max-height: 3rem;
        display: flex;
        justify-content: end;
        align-items: center;
        border-top: 1px solid #ccc;
        padding-right: 2rem;

        button {
            margin-left: 1rem;
            height: fit-content;
            border: 0;
            background-color: white;
            box-shadow: 0 0 1px 1px #ccc;
            border-radius: 4px;
            cursor: pointer;
        }

        button:nth-child(2) {
            background-color: #1e7cda;
            color: white;
        }
    }
}
</style>
