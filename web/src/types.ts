export interface Host {
  alias: string
  group: string | null
  hostname: string | null
  user: string | null
  port: string | null
  identity: string[]
  proxy_jump: string | null
}

export interface HostsPayload {
  path: string
  hosts: Host[]
}
