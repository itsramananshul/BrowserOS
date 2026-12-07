/**
 * @license
 * Copyright 2026 BrowserOS
 * SPDX-License-Identifier: AGPL-3.0-or-later
 */

import { useQueryClient } from '@tanstack/react-query'
import { useEffect, useState } from 'react'
import { Switch } from '@/components/motion/switch'
import { Input } from '@/components/ui/input'
import {
  useAssistantModels,
  useAssistantSettings,
  useSaveAssistantSettings,
} from '@/modules/assistant/assistant.hooks'
import type { AssistantSettings } from '@/modules/assistant/assistant.types'
import { SettingRow, SettingsSection } from './settings.components'

export function AssistantSettingsSection() {
  const settings = useAssistantSettings()
  const models = useAssistantModels()
  const save = useSaveAssistantSettings()
  const queryClient = useQueryClient()
  const [draft, setDraft] = useState<AssistantSettings | null>(null)

  useEffect(() => {
    if (settings.data) setDraft(settings.data)
  }, [settings.data])

  if (!draft) return null

  const persist = (next: AssistantSettings) => {
    setDraft(next)
    save.mutate(next, {
      onSuccess: (saved) =>
        queryClient.setQueryData(['assistant', 'settings'], saved),
    })
  }

  const eligible = (models.data ?? []).filter(
    (model) => model.free || model.local,
  )
  const visibleModels = draft.freeOnly ? eligible : (models.data ?? [])

  return (
    <SettingsSection title="Assistant">
      <SettingRow
        id="assistant-free-only"
        title="Free-only mode"
        description="Only zero-cost or local models may run, including background calls for titles and summaries. Requests for a paid model are blocked instead of being silently upgraded."
        control={
          <Switch
            checked={draft.freeOnly}
            ariaLabel="Free-only mode"
            ariaDescribedBy="assistant-free-only-description"
            onCheckedChange={(checked) => {
              if (
                !checked &&
                !window.confirm(
                  'Turn off free-only mode? The assistant may then use paid models you have configured, which can cost money.',
                )
              ) {
                return
              }
              persist({ ...draft, freeOnly: checked })
            }}
          />
        }
      />

      <SettingRow
        id="assistant-default-model"
        title="Default model"
        description={
          draft.freeOnly
            ? 'Chosen from models with verified zero cost or a local endpoint.'
            : 'Used for new conversations. A conversation can switch models later.'
        }
        control={
          <select
            aria-label="Default model"
            value={
              draft.defaultModel
                ? `${draft.defaultModel.providerID}/${draft.defaultModel.id}`
                : ''
            }
            onChange={(event) => {
              const value = event.target.value
              if (!value) {
                persist({ ...draft, defaultModel: null })
                return
              }
              const found = visibleModels.find(
                (model) => `${model.providerId}/${model.id}` === value,
              )
              persist({
                ...draft,
                defaultModel: found
                  ? { id: found.id, providerID: found.providerId }
                  : null,
              })
            }}
            className="h-9 max-w-[240px] rounded-md border border-border bg-background px-2 text-sm"
          >
            <option value="">Automatic</option>
            {visibleModels.map((model) => (
              <option
                key={`${model.providerId}/${model.id}`}
                value={`${model.providerId}/${model.id}`}
              >
                {model.name || model.id}
                {model.local ? ' · local' : model.free ? ' · free' : ''}
              </option>
            ))}
          </select>
        }
      />

      <SettingRow
        id="assistant-concurrency"
        title="Maximum concurrent agents"
        description="How many browser agents may run at the same time. A conservative limit keeps browsing responsive."
        control={
          <Input
            aria-label="Maximum concurrent agents"
            type="number"
            min={1}
            max={16}
            value={draft.maxConcurrentAgents}
            onChange={(event) =>
              setDraft({
                ...draft,
                maxConcurrentAgents: Number(event.target.value) || 1,
              })
            }
            onBlur={() => persist(draft)}
            className="h-9 w-24"
          />
        }
      />

      <SettingRow
        id="assistant-task-limit"
        title="Maximum agents per task"
        description="A hard ceiling on how many agents one request can spawn. Agents cannot spawn further agents."
        control={
          <Input
            aria-label="Maximum agents per task"
            type="number"
            min={1}
            max={32}
            value={draft.maxAgentsPerTask}
            onChange={(event) =>
              setDraft({
                ...draft,
                maxAgentsPerTask: Number(event.target.value) || 1,
              })
            }
            onBlur={() => persist(draft)}
            className="h-9 w-24"
          />
        }
      />

      <SettingRow
        id="assistant-budget"
        title="Task budget"
        description="Stop a task when its estimated model spend reaches this many US dollars. Zero disables the limit."
        control={
          <Input
            aria-label="Task budget in US dollars"
            type="number"
            min={0}
            step="0.01"
            value={draft.taskBudgetUsd}
            onChange={(event) =>
              setDraft({
                ...draft,
                taskBudgetUsd: Number(event.target.value) || 0,
              })
            }
            onBlur={() => persist(draft)}
            className="h-9 w-28"
          />
        }
      />

      {save.isError ? (
        <p className="px-5 py-3 text-destructive text-sm">
          {save.error instanceof Error
            ? save.error.message
            : 'Could not save assistant settings.'}
        </p>
      ) : null}
      {save.isPending ? (
        <p className="px-5 py-3 text-ink-2 text-xs">Saving…</p>
      ) : null}
    </SettingsSection>
  )
}
