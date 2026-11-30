<script setup lang="ts">
import { ref } from "vue";
import { useConfigStore } from "@/store/configStore";
import MyDialog from "@/components/myDialog/index.vue";
import { type Proxies } from "@/types/type.ts";
import { switchProxyStatusChain, deleteProxyChain } from "@/hooks/chains.ts";
import { ProxyOperation } from "@/types/type.ts";
import { refreshConfigData } from "@/hooks/chains.ts";

// enum FRPConfigOperation {
//     Create = "Create",
//     Edit = "Edit",
//     Delete = "Delete",
// }

const configStore = useConfigStore();

const dialogModel = ref({
    proxy: {} as Proxies,
    operation: ProxyOperation.Add,
    isShowDialog: false,
});

const rotating = ref<boolean>(false);

function rotate() {
    rotating.value = false;
    requestAnimationFrame(() => {
        rotating.value = true;
    });
}

async function refreshData() {
    await refreshConfigData();
}

document.addEventListener("contextmenu", (e) => {
    e.preventDefault();
});
</script>

<template>
    <div class="status">
        <MyDialog v-model="dialogModel"></MyDialog>
        <div class="title">
            <h3>代理列表</h3>
            <div class="btn">
                <div class="refresh" :class="{ rotating }" @click="(refreshData(), rotate())">
                    <PhArrowClockwise :size="22" weight="fill" />
                </div>
                <button
                    @click="
                        ((dialogModel.isShowDialog = true),
                        (dialogModel.operation = ProxyOperation.Add))
                    "
                >
                    +添加代理
                </button>
            </div>
        </div>
        <div class="inside">
            <el-table
                height="100%"
                :data="configStore.config.proxies"
                stripe
                width:
                100%
                ref="tableRef"
            >
                <el-table-column prop="name" label="代理名称" width="180" align="center" />
                <el-table-column prop="type" label="代理类型" width="180" align="center" />
                <el-table-column prop="localIp" label="本地地址" align="center">
                    <template #default="scoped">
                        {{ scoped.row.localIp }}:{{ scoped.row.localPort }}
                    </template>
                </el-table-column>
                <el-table-column prop="remotePort" label="远端端口" align="center" />
                <el-table-column prop="enabled" label="状态" align="center">
                    <template #default="scoped">
                        <el-tag
                            type="success"
                            effect="dark"
                            v-show="scoped.row.enabled"
                            :disable-transitions="true"
                        >
                            已启用
                        </el-tag>
                        <el-tag
                            type="info"
                            effect="dark"
                            v-show="!scoped.row.enabled"
                            :disable-transitions="true"
                        >
                            未启用
                        </el-tag>
                    </template>
                </el-table-column>
                <el-table-column prop="enabled" label="操作" min-width="120" align="center">
                    <template #default="scoped">
                        <el-button
                            link
                            type="primary"
                            size="small"
                            @click="
                                ((dialogModel.operation = ProxyOperation.Edit),
                                (dialogModel.proxy = scoped.row),
                                (dialogModel.isShowDialog = true))
                            "
                        >
                            <PhPencilSimpleLine :size="16" weight="duotone" />
                        </el-button>
                        <el-button
                            link
                            type="primary"
                            size="small"
                            @click="switchProxyStatusChain(scoped.row.name)"
                        >
                            <PhPause :size="16" weight="duotone" v-if="scoped.row.enabled" />
                            <PhPlay :size="16" weight="duotone" v-else />
                        </el-button>
                        <el-button
                            link
                            type="primary"
                            size="small"
                            @click="deleteProxyChain(scoped.row.name)"
                        >
                            <PhTrash :size="16" weight="duotone" />
                        </el-button>
                    </template>
                </el-table-column>
            </el-table>
        </div>
    </div>
</template>

<style lang="scss" scoped>
@use "../../assets/css/main.scss" as *;
@use "../../assets/css/proxyType.scss";

.status {
    width: 100%;
    max-width: 100%;
    height: 100%;
    max-height: 100%;
    overflow: hidden;
    user-select: none;
    border: 1px solid #ebebeb;
    border-radius: 6px;
    position: relative;
    box-sizing: border-box;
    padding: 1rem 0.8rem;
    display: flex;
    flex-direction: column;
    background-color: white;
    -webkit-user-select: none;
    user-select: none;

    .title {
        display: flex;
        justify-content: space-between;
        padding-bottom: 6px;

        .refresh {
            display: flex;
            align-items: center;

            &.rotating {
                animation: rotate360 0.5s ease;
            }
        }

        @keyframes rotate360 {
            from {
                transform: rotate(0deg);
            }
            to {
                transform: rotate(360deg);
            }
        }

        .btn {
            display: flex;
            gap: 1rem;

            .refresh,
            button {
                cursor: pointer;
            }
        }
    }

    h3 {
        padding: 0;
        margin: 0.2rem 0;
    }

    .inside {
        height: 90%;
        flex: 1;
        min-width: 0;
        border: 1px solid #ccc;
        border-radius: 6px;
        overflow: hidden;

        .typeItem {
            padding: 0.4rem 0.6rem;
            border-radius: 2px;
        }

        .type,
        .state {
            font-weight: bold;
            font-size: 14px;
        }

        // table {
        //     // flex: 1;
        //     width: 100%;
        //     height: fit-content;
        //     border-spacing: 0;
        //     overflow: hidden;
        //     overflow-y: scroll;

        //     thead {
        //         th {
        //             position: sticky;
        //             top: 0;
        //             background-color: rgb(246, 249, 252);
        //             letter-spacing: 3px;
        //         }
        //         tr {
        //             height: 2.4rem;
        //         }
        //     }

        //     tbody {
        //         tr:hover {
        //             background-color: #f1f1f1;
        //         }
        //         .opration {
        //             display: flex;
        //             padding: 0 1rem;
        //             align-items: center;
        //             justify-content: space-around;

        //             span {
        //                 cursor: pointer;
        //             }
        //         }
        //     }

        //     td {
        //         border-top: 1px solid #e9e9e9;
        //         height: 3rem;
        //     }
        //     .name {
        //         width: 10rem;
        //         max-width: 10rem;
        //         overflow-x: scroll;
        //         scrollbar-width: thin;
        //         scrollbar-color: #00000000 #00000000;
        //     }
        //     .running {
        //         background-color: rgba(12, 208, 12, 0.222);
        //         color: rgb(14, 145, 77);
        //         padding: 0.4rem 0.6rem;
        //         border-radius: 2px;
        //     }
        //     .nowork {
        //         background-color: rgba(128, 129, 128, 0.222);
        //         color: rgb(135, 135, 135);
        //         padding: 0.4rem 0.6rem;
        //         border-radius: 2px;
        //     }
        // }
    }
}
</style>
