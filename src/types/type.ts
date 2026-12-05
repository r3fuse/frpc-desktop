export type ProxyType = "tcp" | "udp" | "http" | "https";

export interface Proxies {
    name: string;
    type: ProxyType;
    enabled?: boolean;
    localIp?: string;
    localPort?: number;
    remotePort?: number;
}

export interface Config {
    serverAddr?: string;
    serverPort?: number;
    proxies?: Proxies[];
    auth?: AuthClientConfig;
    transport?: ClientTransportConfig;
}

export type AuthMethod = "token" | "oidc" | null;

export type additionalScopesType = "HeartBeats" | "NewWorkConns";

interface FileValueSource {
    type: "file";
    file: FileSource;
}

interface ExecValueSource {
    type: "exec";
    exec: ExecSource;
}

interface FileSource {
    path: string;
}

interface ExecSource {
    command: string;
    args?: string[];
    env?: ExecEnvVar[];
}

interface ExecEnvVar {
    name: string;
    value: string;
}

interface AuthOIDCClientConfig {
    clientID?: string;
    clientSecret?: string;
    audience?: string;
    scope?: string;
    tokenEndpointURL?: string;
    additionalEndpointParams?: Map<string, string>;
    trustedCaFile?: string;
    insecureSkipVerify?: boolean;
    proxyURL?: string;
    tokenSource?: FileValueSource | ExecValueSource;
}

interface AuthClientConfig {
    method?: AuthMethod;
    token?: string | null;
    additionalScopes?: additionalScopesType[];
    tokenSource?: FileValueSource | ExecValueSource;
    oidc?: AuthOIDCClientConfig;
}

type Protocol = "tcp" | "kcp" | "quic" | "websocket" | "wss";

interface ClientTransportConfig {
    protocol?: Protocol;
    dialServerTimeout?: number;
    dialServerKeepalive?: number;
    connectServerLocalIP?: string;
    poolCount?: number;
    tcpMux?: boolean;
    tcpMuxKeepaliveInterval?: number;
    quic?: QuicOptions;
    heartbeatInterval?: number;
    heartbeatTimeout?: number;
    tls?: TLSClientConfig;
}

interface QuicOptions {
    keepalivePeriod?: number;
    maxIdleTimeout?: number;
    maxIncomingStreams?: number;
}

interface TLSClientConfig {
    enable?: boolean;
    disableCustomTLSFirstByte?: boolean;
    certFile: string;
    keyFile: string;
    trustedCaFile?: string;
    serverName?: string;
}

export enum ProxyOperation {
    Add,
    Edit,
}
