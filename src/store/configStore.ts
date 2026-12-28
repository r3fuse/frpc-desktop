import { defineStore } from "pinia";
import { ref } from "vue";
// import { Config, Proxies } from "@/types/type";
import { Proxies, Config } from "@/types/type";
import { defaultConfig } from "@/utils/default";

export const useConfigStore = defineStore("config", () => {
    const config = ref<Config>({ ...defaultConfig });

    function get_config(): Readonly<Config> {
        return config.value;
    }

    function set_config(data: Config) {
        config.value = data;
    }

    function set_config_default() {
        console.log("touch set_config_default");
        config.value = { ...defaultConfig };
    }

    function get_proxy(): Proxies[] | undefined {
        return config.value.proxies ?? [];
    }

    return { config, set_config, get_config, set_config_default, get_proxy };
});
