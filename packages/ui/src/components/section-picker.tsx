"use client";

import * as Dialog from "@radix-ui/react-dialog";
import { Search, X } from "lucide-react";
import { useEffect, useRef, useState } from "react";
import { fa } from "../i18n/fa";
import { Button } from "./button";

function normalize(text: string) {
  return text
    .normalize("NFKC")
    .replace(/ي/gu, "ی")
    .replace(/ك/gu, "ک")
    .replace(/[\p{M}\s\u200C]/gu, "");
}

type SectionOption<Id extends string> = { id: Id; label: string };

export function SectionPicker<Id extends string>({
  sections,
  onSelect,
  focusSelection,
}: {
  sections: readonly SectionOption<Id>[];
  onSelect: (id: Id) => void;
  focusSelection: () => void;
}) {
  const [open, setOpen] = useState(false);
  const [query, setQuery] = useState("");
  const selected = useRef(false);
  const matches = sections.filter(({ label }) =>
    normalize(label).includes(normalize(query)),
  );

  useEffect(() => {
    function onKeyDown(event: KeyboardEvent) {
      if (
        (event.ctrlKey || event.metaKey) &&
        (event.code === "KeyK" || event.key.toLowerCase() === "k") &&
        !event.isComposing
      ) {
        event.preventDefault();
        if (event.repeat) return;
        setQuery("");
        setOpen(true);
      }
    }
    window.addEventListener("keydown", onKeyDown);
    return () => window.removeEventListener("keydown", onKeyDown);
  }, []);

  function choose(id: Id) {
    selected.current = true;
    onSelect(id);
    setOpen(false);
  }

  return (
    <Dialog.Root
      open={open}
      onOpenChange={(next) => {
        if (next) setQuery("");
        setOpen(next);
      }}
    >
      <Dialog.Trigger asChild>
        <Button
          variant="secondary"
          className="border-line"
          aria-keyshortcuts="Control+k Meta+k"
        >
          <Search className="size-4" aria-hidden="true" />
          {fa.jumpToSection}
        </Button>
      </Dialog.Trigger>
      <Dialog.Portal>
        <Dialog.Overlay className="fixed inset-0 z-30 bg-sidebar/60" />
        <Dialog.Content
          aria-describedby={undefined}
          className="fixed inset-x-4 inset-bs-[15vh] z-40 mx-auto h-fit max-h-[70vh] max-w-lg overflow-auto rounded-md border border-line bg-surface p-5 shadow-xl"
          onCloseAutoFocus={(event) => {
            if (!selected.current) return;
            event.preventDefault();
            selected.current = false;
            focusSelection();
          }}
        >
          <header className="mb-4 flex items-center justify-between gap-3">
            <Dialog.Title className="text-lg font-bold">
              {fa.jumpToSection}
            </Dialog.Title>
            <Dialog.Close asChild>
              <Button variant="ghost" aria-label={fa.close}>
                <X className="size-4" aria-hidden="true" />
              </Button>
            </Dialog.Close>
          </header>
          <form
            onSubmit={(event) => {
              event.preventDefault();
              if (matches[0]) choose(matches[0].id);
            }}
          >
            <input
              type="search"
              aria-label={fa.searchSections}
              placeholder={fa.searchSections}
              value={query}
              autoFocus
              className="w-full rounded-md border border-control bg-canvas px-3 py-2 focus-visible:outline-2 focus-visible:outline-focus"
              onChange={(event) => setQuery(event.currentTarget.value)}
            />
          </form>
          {matches.length > 0 ? (
            <ul className="mt-3 space-y-1">
              {matches.map(({ id, label }) => (
                <li key={id}>
                  <Button
                    variant="ghost"
                    className="w-full justify-start"
                    onClick={() => choose(id)}
                  >
                    {label}
                  </Button>
                </li>
              ))}
            </ul>
          ) : (
            <p className="mt-3 text-sm text-fg-muted" role="status">
              {fa.noMatchingSections}
            </p>
          )}
        </Dialog.Content>
      </Dialog.Portal>
    </Dialog.Root>
  );
}
