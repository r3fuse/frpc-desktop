<script setup lang="ts">
import { ref, useTemplateRef, watch, computed } from "vue";
import { Proxies, ProxyOperation } from "@/types/type";
import { updateProxyChain, addProxyChain } from "@/hooks/chains";
import { notification } from "@/utils/notification";
import { DialogTransition } from "element-plus";

const model = defineModel<{
    proxy: Proxies;
    operation: ProxyOperation;
    isShowDialog: boolean;
}>();

const defaultForm: Proxies = {
    name: "",
    type: "tcp",
    enabled: true,
    localIp: "",
    localPort: 80,
    remotePort: 80,
};
const form = ref<Proxies>({ ...defaultForm });
const currentAnimation = ref("bounce");
const isObjectConfig = ref(false);
const transitionConfig = computed<DialogTransition>(() => {
    if (isObjectConfig.value) {
        return {
            name: "dialog-custom-object",
            appear: true,
            mode: "out-in",
            duration: 500,
        };
    }
    return `dialog-${currentAnimation.value}`;
});
const myDialog = useTemplateRef<HTMLDialogElement>("myDialog");

function updateProxy(name: string, newProxy: Proxies) {
    updateProxyChain(name, newProxy);
    model.value!.isShowDialog = false;
}

async function saveProxy(proxy: Proxies) {
    try {
        await addProxyChain(proxy);
        model.value!.isShowDialog = false;
    } catch (error) {
        console.log("catch inside");
        if (error instanceof Error) {
            console.log("属于 Error", error);
            notification({
                msg_type: "Error",
                message: error.message,
                title: "error",
            });
        }
        if (typeof error == "string") {
            console.log("属于 string", error);
            notification({
                msg_type: "Error",
                message: error,
                title: "error",
            });
        }
    }
}
watch(
    () => model.value?.isShowDialog,
    (show) => {
        if (show) {
            if (model.value?.operation == ProxyOperation.Edit) {
                form.value = { ...model.value.proxy };
            } else {
                form.value = { ...defaultForm };
            }
            myDialog.value?.showModal();
        } else {
            myDialog.value?.close();
        }
    },
);
</script>

<template>
    <el-dialog
        v-model="model!.isShowDialog"
        class="custom-transition-dialog"
        :title="`${model!.operation == 0 ? '添加' : '修改'}代理`"
        width="50%"
        :transition="transitionConfig"
    >
        <template #header="{ titleId, titleClass }">
            <div
                class="dialog_header"
                style="position: -webkit-sticky; position: sticky; top: 10px"
            >
                <h4 :id="titleId" :class="titleClass" style="margin: 0">
                    {{ model!.operation == 0 ? "添加" : "编辑" }}代理
                </h4>
            </div>
        </template>
        <el-scrollbar height="50vh">
            <div class="main">
                <h3>基础配置</h3>
                <p>代理名称：</p>
                <input type="text" v-model="form.name" />
                <p>内网地址：</p>
                <input type="text" v-model="form.localIp" />
                <p>内网端口：</p>
                <input type="number" max="65536" min="1" v-model.number="form.localPort" />
                <p>代理类型：</p>
                <select v-model="form.type">
                    <option value="tcp">TCP</option>
                    <option value="udp">UDP</option>
                    <option value="http">HTTP</option>
                    <option value="https">HTTPS</option>
                    <option value="tcpmux">TCPMUX</option>
                    <option value="stcp">STCP</option>
                    <option value="sudp">SUCP</option>
                    <option value="xtcp">XTCP</option>
                </select>
                <div>
                    <h3>远程配置</h3>
                    <p>远程端口</p>
                    <input
                        type="number"
                        max="65536"
                        min="1"
                        v-model.number="form.remotePort"
                        :disabled="form.type.includes('http')"
                    />
                </div>
                <div class="high">
                    <h3>高级配置</h3>
                    <p>是否启用</p>
                    <button
                        class="switch"
                        :class="{ active: form.enabled }"
                        @click="form.enabled = !form.enabled"
                    >
                        <span class="dot"></span>
                    </button>
                </div>
            </div>
        </el-scrollbar>
        <template #footer>
            <el-button @click="model!.isShowDialog = false">取消</el-button>
            <el-button
                type="primary"
                @click="
                    (model?.operation == ProxyOperation.Add
                        ? saveProxy(form)
                        : updateProxy(model!.proxy.name, form),
                    (model!.isShowDialog = false))
                "
            >
                {{ model!.operation == 0 ? "保存" : "修改" }}
            </el-button>
        </template>
    </el-dialog>
</template>

<style lang="scss" scoped>
.main {
    padding: 0 1rem;
    overflow: hidden;
    overflow-y: auto;
    box-sizing: border-box;

    input {
        width: 100%;
    }
    h3 {
        margin-bottom: 0;
    }
    p {
        margin: 0;
        margin-top: 6px;
    }
    .high {
        .switch {
            width: 50px;
            height: 26px;
            padding: 2px;
            border: none;
            border-radius: 14px;
            background: #ccc;
            cursor: pointer;

            .dot {
                display: block;
                width: 22px;
                height: 22px;
                border-radius: 50%;
                background: white;

                transform: translateX(0);
                transition: transform 200ms ease;
            }

            &.active {
                background: #409eff;

                .dot {
                    transform: translateX(24px);
                }
            }
        }
    }
}
</style>
