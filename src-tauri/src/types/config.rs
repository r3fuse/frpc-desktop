use std::collections::HashMap;

use serde::{Deserialize, Serialize};

#[allow(dead_code)]
#[derive(Debug, serde::Serialize, Clone)]
pub enum MessageType {
    Success,
    Warning,
    Error,
}

#[derive(Debug, serde::Serialize, Clone)]
pub struct MsgType {
    pub msg_type: MessageType,
    pub title: String,
    pub message: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Proxies {
    pub name: String,
    pub r#type: ProxyType,
    pub enabled: Option<bool>,
    pub local_ip: Option<String>,
    pub local_port: Option<u16>,
    pub remote_port: Option<u16>,
}
#[derive(Debug, Serialize, Deserialize, Clone)]
#[serde(rename_all = "camelCase")]
pub struct Config {
    pub server_addr: String,
    pub server_port: u16,
    #[serde(default = "default_nat_hole_stun_server")]
    pub nat_hole_stun_server: Option<String>,
    pub auth: Option<AuthClientConfig>,
    pub proxies: Option<Vec<Proxies>>,
    pub transport: Option<ClientTransportConfig>,
    pub log: Option<LogConfig>,
}

fn default_nat_hole_stun_server() -> Option<String> {
    Some(String::from("stun.easyvoip.com:3478"))
}

#[derive(Debug, Serialize, Deserialize, Default, Clone)]
#[serde(rename_all = "camelCase")]
pub struct LogConfig {
    #[serde(default = "default_disable_print_color")]
    pub disable_print_color: bool,
}

fn default_disable_print_color() -> bool {
    return false;
}

#[derive(Debug, Serialize, Deserialize, Clone, Copy)]
#[serde(rename_all = "camelCase")]
pub enum AuthClientMethod {
    Token,
    Oidc,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
#[serde(rename_all = "camelCase")]
pub struct AuthClientConfig {
    pub method: Option<AuthClientMethod>,
    pub additional_scopes: Option<Vec<AdditionalScopes>>,
    pub token: Option<String>,
    pub token_source: Option<ValueSource>,
    pub oidc: Option<AuthOIDCClientConfig>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum ProxyType {
    Tcp,
    Udp,
    Http,
    Https,
    Tcpmux,
    Stcp,
    Sudp,
    Xtcp,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum AdditionalScopes {
    HeartBeats,
    NewWorkConns,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
#[serde(tag = "type", rename_all = "camelCase")]
pub enum ValueSource {
    File { file: FileSource },
    Exec { exec: ExecSource },
}

#[derive(Debug, Serialize, Deserialize, Clone)]
#[serde(rename_all = "camelCase")]
pub struct AuthOIDCClientConfig {
    pub client_i_d: Option<String>,
    pub client_secret: Option<String>,
    pub audience: Option<String>,
    pub scope: Option<String>,
    pub token_endpoint_u_r_l: Option<String>,
    pub additional_endpoint_params: Option<HashMap<String, String>>,
    pub trusted_ca_file: Option<String>,
    pub insecure_skip_verify: Option<bool>,
    pub proxy_u_r_l: Option<String>,
    pub token_source: Option<ValueSource>,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
#[serde(rename_all = "camelCase")]
pub struct FileSource {
    path: String,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
#[serde(rename_all = "camelCase")]
pub struct ExecSource {
    command: String,
    args: Option<Vec<String>>,
    env: Option<Vec<ExecEnvVar>>,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
#[serde(rename_all = "camelCase")]
pub struct ExecEnvVar {
    name: String,
    value: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Protocol {
    Tcp,
    Kcp,
    Quic,
    Websocket,
    Wss,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ClientTransportConfig {
    #[serde(default = "default_protocol")]
    pub protocol: Option<Protocol>,
    #[serde(default = "default_timeout")]
    pub dial_server_timeout: Option<i32>,
    pub dial_server_keepalive: Option<i32>,
    pub connect_server_local_i_p: Option<String>,
    #[serde(default = "default_pool_count")]
    pub pool_count: Option<i32>,
    #[serde(default = "default_tcp_mux")]
    pub tcp_mux: Option<bool>,
    #[serde(default = "default_tcp_mux_keepalive_interval")]
    pub tcp_mux_keepalive_interval: Option<i32>,
    #[serde(default = "default_quic")]
    pub quic: Option<QUICOptions>,
    #[serde(default = "default_heartbeat_interval")]
    pub heartbeat_interval: Option<i32>,
    #[serde(default = "default_heartbeat_timeout")]
    pub heartbeat_timeout: Option<i32>,
    pub tls: Option<TLSClientConfig>,
}

fn default_protocol() -> Option<Protocol> {
    Some(Protocol::Tcp)
}

fn default_timeout() -> Option<i32> {
    Some(10)
}

fn default_pool_count() -> Option<i32> {
    Some(10)
}

fn default_tcp_mux() -> Option<bool> {
    Some(true)
}

fn default_tcp_mux_keepalive_interval() -> Option<i32> {
    Some(30)
}

fn default_quic() -> Option<QUICOptions> {
    Some(QUICOptions::default())
}

fn default_heartbeat_interval() -> Option<i32> {
    Some(30)
}

fn default_heartbeat_timeout() -> Option<i32> {
    Some(90)
}

#[derive(Debug, Serialize, Deserialize, Clone, Default)]
#[serde(rename_all = "camelCase")]
pub struct QUICOptions {
    #[serde(default = "default_keep_alive_period")]
    pub keep_alive_period: Option<i32>,
    #[serde(default = "default_max_idle_timeout")]
    pub max_idle_timeout: Option<i32>,
    #[serde(default = "default_max_incoming_streams")]
    pub max_incoming_streams: Option<i32>,
}

fn default_keep_alive_period() -> Option<i32> {
    Some(10)
}

fn default_max_idle_timeout() -> Option<i32> {
    Some(30)
}

fn default_max_incoming_streams() -> Option<i32> {
    Some(100000)
}

#[derive(Debug, Serialize, Deserialize, Clone, Default)]
#[serde(rename_all = "camelCase")]
pub struct TLSClientConfig {
    #[serde(default = "default_enable")]
    pub enable: bool,
    #[serde(default = "default_disable_custom_t_l_s_frist_byte")]
    pub disable_custom_t_l_s_frist_byte: bool,
    //TLSConfig
    pub cret_file: String,
    pub key_file: String,
    pub trusted_file: Option<String>,
    pub server_name: Option<String>,
}

fn default_enable() -> bool {
    true
}

fn default_disable_custom_t_l_s_frist_byte() -> bool {
    true
}

impl Default for Config {
    fn default() -> Self {
        Self {
            server_addr: String::from(""),
            server_port: 7000,
            nat_hole_stun_server: Some("stun.easyvoip.com:3478".to_string()),
            auth: Some(AuthClientConfig {
                method: None,
                additional_scopes: None,
                token: None,
                token_source: None,
                oidc: None,
            }),
            proxies: None,
            transport: Some(ClientTransportConfig {
                protocol: Some(Protocol::Tcp),
                dial_server_timeout: Some(10),
                dial_server_keepalive: Some(30),
                connect_server_local_i_p: None,
                pool_count: Some(10),
                tcp_mux: Some(true),
                tcp_mux_keepalive_interval: Some(30),
                quic: Some(QUICOptions {
                    keep_alive_period: Some(30),
                    max_idle_timeout: Some(30),
                    max_incoming_streams: Some(1000),
                }),
                heartbeat_interval: Some(30),
                heartbeat_timeout: Some(30),
                tls: None,
            }),
            log: None,
        }
    }
}
