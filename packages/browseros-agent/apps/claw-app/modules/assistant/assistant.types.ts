/**
 * @license
 * Copyright 2026 BrowserOS
 * SPDX-License-Identifier: AGPL-3.0-or-later
 *
 * Product-facing assistant types. Mirrors the normalized DTOs returned by
 * claw-server's /api/v1/assistant routes.
 */

export type AssistantMode = 'ask' | 'agent'

export interface AssistantModelRef {
  id: string
  providerID: string
  variant?: string
}

export interface AssistantModel {
  id: string
  modelId: string
  providerId: string
  name: string
  family?: string | null
  enabled: boolean
  status?: string | null
  tools: boolean
  vision: boolean
  contextWindow?: number | null
  outputLimit?: number | null
  costInput?: number | null
  costOutput?: number | null
  free: boolean
  local: boolean
}

export interface TokenUsage {
  input: number
  output: number
  reasoning: number
  cacheRead: number
  cacheWrite: number
}

export interface AssistantSession {
  id: string
  title?: string | null
  parentId?: string | null
  agent?: string | null
  model?: AssistantModelRef | null
  directory?: string | null
  created?: number | null
  updated?: number | null
  costUsd: number
  tokens: TokenUsage
}

export interface AssistantToolCall {
  id: string
  name: string
  status: string
  input?: unknown
  output?: string | null
  error?: string | null
}

export interface AssistantMessage {
  id: string
  role: 'user' | 'assistant'
  created: number
  text: string
  reasoning: string
  tools: AssistantToolCall[]
  model?: AssistantModelRef | null
  costUsd: number
  tokens: TokenUsage
  error?: string | null
}

export type AssistantStreamEvent =
  | { type: 'connected' }
  | { type: 'text_started'; session_id: string; assistant_message_id?: string }
  | {
      type: 'text_delta'
      session_id: string
      assistant_message_id?: string
      ordinal?: number
      delta: string
    }
  | {
      type: 'text_ended'
      session_id: string
      assistant_message_id?: string
      text?: string
    }
  | { type: 'reasoning_started'; session_id: string }
  | { type: 'reasoning_delta'; session_id: string; delta: string }
  | { type: 'reasoning_ended'; session_id: string }
  | {
      type: 'tool_called'
      session_id: string
      tool_name?: string
      input?: unknown
      raw: unknown
    }
  | {
      type: 'tool_result'
      session_id: string
      tool_name?: string
      output?: unknown
      error?: string | null
      raw: unknown
    }
  | {
      type: 'permission_asked'
      session_id: string
      permission_id?: string
      tool_name?: string
      resources: string[]
      raw: unknown
    }
  | { type: 'completed'; session_id: string; raw: unknown }
  | { type: 'failed'; session_id: string; error: string; raw: unknown }
  | { type: 'interrupted'; session_id: string; raw: unknown }

export interface PermissionRequest {
  id: string
  sessionID: string
  action: string
  resources: string[]
  metadata?: unknown
  message?: string | null
}

export type PermissionDecision = 'once' | 'always' | 'reject'

export interface AssistantSettings {
  freeOnly: boolean
  defaultMode: AssistantMode
  defaultModel?: AssistantModelRef | null
  maxConcurrentAgents: number
  maxAgentsPerTask: number
  taskBudgetUsd: number
  memoryEnabled: boolean
  remoteEnabled: boolean
  remotePort: number
}
