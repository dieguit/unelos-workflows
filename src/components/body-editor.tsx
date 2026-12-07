import { useDelayedFlag } from "@/hooks/use-delayed-flag"
import { useState } from "react"
import { MarkdownEditor } from "@/components/markdown-editor"
import type { MarkdownSource } from "./markdown-preview"
import { Button } from "@/components/ui/button"
import { Field, FieldLabel } from "@/components/ui/field"

/** Full-height Markdown editor that opens over the main content (SKILL.md, Agent instructions). */
export function BodyEditor({
  title,
  label,
  body,
  source,
  onChange,
  onCancel,
  onSave,
  onBlur,
  readOnly,
}: {
  title: string
  label: string
  body: string
  source: MarkdownSource
  onChange?: (body: string) => void
  onCancel: () => void
  onSave?: () => Promise<void>
  onBlur?: () => void
  /** Viewing only: hides Save and relabels Cancel as Close. */
  readOnly?: boolean
}) {
  const [saving, setSaving] = useState(false)
  const visualSaving = useDelayedFlag(saving)
  return (
    <div inert={saving} className="flex h-full min-h-96 flex-col gap-4">
      <header className="flex items-center gap-3">
        <h1 className="flex min-w-0 flex-1 items-baseline gap-2 text-xl font-semibold">
          <span className="truncate">{title}</span>
          <span className="font-mono text-sm font-normal text-muted-foreground">
            {label}
          </span>
        </h1>
        <Button variant="secondary" onClick={onCancel} disabled={visualSaving}>
          {readOnly ? "Close" : "Cancel"}
        </Button>
        {!readOnly && (
          <Button
            disabled={visualSaving}
            onClick={() => {
              if (saving || !onSave) return
              setSaving(true)
              void onSave().finally(() => setSaving(false))
            }}
          >
            {visualSaving ? "Saving…" : "Save and close"}
          </Button>
        )}
      </header>
      <Field className="min-h-0 flex-1" onBlur={onBlur}>
        <FieldLabel className="sr-only">
          {title} {label}
        </FieldLabel>
        <MarkdownEditor
          autoFocus={!readOnly}
          readOnly={readOnly}
          aria-label={`${title} ${label}`}
          value={body}
          source={source}
          onChange={onChange}
          className="flex-1"
        />
      </Field>
    </div>
  )
}
