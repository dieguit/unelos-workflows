import { createContext, useContext, useEffect, useState } from "react"
import { invoke } from "@tauri-apps/api/core"
import Markdown, { type Components } from "react-markdown"
import remarkGfm from "remark-gfm"

export type MarkdownSource =
  | { kind: "skill"; root: string | null; id: string }
  | { kind: "agent" | "task"; root: string | null; id: string; draft: boolean }
  | {
      kind: "workflow"
      root: string | null
      id: string
      step: string | null
      worker: number | null
    }
  | { kind: "artifact"; runId: string; path: string }

const SourceContext = createContext<MarkdownSource | null>(null)

function relativeImagePath(src: string) {
  if (/^(?:[a-z][a-z\d+.-]*:|\/|#|\?)/i.test(src)) return null
  try {
    return decodeURIComponent(src.split(/[?#]/, 1)[0])
  } catch {
    return ""
  }
}

const PreviewImage: NonNullable<Components["img"]> = ({ alt, src, title }) => {
  const source = useContext(SourceContext)
  const relative = src ? relativeImagePath(src) : null
  const [image, setImage] = useState<{
    source: MarkdownSource
    relative: string
    url: string
  }>()
  useEffect(() => {
    if (!source || !relative) return
    let active = true
    invoke<string>("read_markdown_image", {
      root: "root" in source ? source.root : null,
      source,
      relative,
    }).then(
      (url) => {
        if (active) setImage({ source, relative, url })
      },
      () => {}
    )
    return () => {
      active = false
    }
  }, [source, relative])
  const localUrl =
    image && image.source === source && image.relative === relative
      ? image.url
      : undefined
  return (
    <img
      alt={alt}
      title={title}
      src={relative === null ? src || undefined : localUrl}
    />
  )
}

const components = { img: PreviewImage }

export function MarkdownPreview({
  value,
  source,
}: {
  value: string
  source: MarkdownSource
}) {
  return (
    <SourceContext.Provider value={source}>
      <Markdown components={components} remarkPlugins={[remarkGfm]}>
        {value}
      </Markdown>
    </SourceContext.Provider>
  )
}
