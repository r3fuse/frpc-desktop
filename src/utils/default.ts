import { Config } from "@/types/type.ts";

export const defaultConfig: Config = {
    serverAddr: "",
    serverPort: 7000,
    natHoleStunServer: "stun.easyvoip.com:3478",
    proxies: [],
    auth: {
        method: "",
        additionalScopes: [],
        oidc: {
            clientID: "",
            clientSecret: "",
            audience: "",
            scope: "",
            tokenEndpointURL: "",
            additionalEndpointParams: new Map<string, string>(),
            trustedCaFile: "",
            insecureSkipVerify: false,
            proxyURL: "",
            tokenSource: {
                type: "file",
                file: {
                    path: "",
                },
            },
        },
        token: "",
        tokenSource: {
            type: "file",
            file: {
                path: "",
            },
        },
    },

    transport: {
        protocol: "tcp",
        dialServerTimeout: 10,
        dialServerKeepalive: 30,
        poolCount: 10,
        tcpMux: true,
        tcpMuxKeepaliveInterval: 30,
        heartbeatInterval: 30,
        heartbeatTimeout: 90,
        connectServerLocalIP: "",
        tls: {
            enable: false,
            certFile: "",
            keyFile: "",
            serverName: "",
            disableCustomTLSFirstByte: false,
            trustedCaFile: "",
        },
        quic: {
            keepalivePeriod: 30,
            maxIdleTimeout: 30,
            maxIncomingStreams: 1000,
        },
    },
};
