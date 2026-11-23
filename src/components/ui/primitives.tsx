import React from "react";

type ButtonVariant = "primary" | "secondary" | "ghost" | "danger";

export function Button({
  variant = "secondary",
  size = "md",
  className = "",
  ...props
}: React.ButtonHTMLAttributes<HTMLButtonElement> & {
  variant?: ButtonVariant;
  size?: "sm" | "md";
}) {
  const base =
    "inline-flex items-center justify-center gap-2 font-mono font-bold uppercase tracking-[0.1em] leading-none whitespace-nowrap rounded-none transition-colors duration-[120ms] cursor-pointer disabled:opacity-40 disabled:cursor-not-allowed";
  const sizes = {
    sm: "min-h-8 px-2.5 text-[11px] border-2",
    md: "min-h-10 px-4 text-xs border-3",
  }[size];
  const variants: Record<ButtonVariant, string> = {
    primary:
      "bg-ink text-paper border-ink hover:bg-accent hover:border-accent",
    secondary:
      "bg-surface text-ink border-ink hover:bg-ink hover:text-paper",
    ghost:
      "bg-transparent text-ink border-transparent hover:bg-ink hover:text-paper",
    danger:
      "bg-surface text-stop border-stop hover:bg-stop hover:text-paper",
  };
  return (
    <button
      className={`${base} ${sizes} ${variants[variant]} ${className}`}
      {...props}
    />
  );
}

export function Input({
  className = "",
  ...props
}: React.InputHTMLAttributes<HTMLInputElement>) {
  return (
    <input
      className={`h-10 w-full rounded-none border-3 border-ink bg-paper px-3 font-mono text-sm text-ink placeholder:text-mute focus:border-accent focus:shadow-[0_0_0_3px_rgba(75,120,221,.25)] outline-none ${className}`}
      {...props}
    />
  );
}

export function Select({
  className = "",
  children,
  ...props
}: React.SelectHTMLAttributes<HTMLSelectElement>) {
  return (
    <select
      className={`h-10 w-full rounded-none border-3 border-ink bg-paper px-2.5 font-mono text-sm text-ink focus:border-accent focus:shadow-[0_0_0_3px_rgba(75,120,221,.25)] outline-none ${className}`}
      {...props}
    >
      {children}
    </select>
  );
}

export function Checkbox({
  checked,
  onChange,
  label,
}: {
  checked: boolean;
  onChange: (checked: boolean) => void;
  label?: string;
}) {
  return (
    <label className="inline-flex items-center gap-2 cursor-pointer select-none font-mono text-xs uppercase tracking-[0.1em] font-bold text-ink">
      <input
        type="checkbox"
        checked={checked}
        onChange={(e) => onChange(e.target.checked)}
        className="h-[18px] w-[18px] accent-[#4B78DD] rounded-none cursor-pointer"
      />
      {label && <span>{label}</span>}
    </label>
  );
}

export function Slider({
  value,
  min = 0,
  max = 100,
  step = 1,
  onChange,
}: {
  value: number;
  min?: number;
  max?: number;
  step?: number;
  onChange: (val: number) => void;
}) {
  return (
    <input
      type="range"
      min={min}
      max={max}
      step={step}
      value={value}
      onChange={(e) => onChange(Number(e.target.value))}
      className="w-full accent-[#4B78DD] cursor-pointer"
    />
  );
}

export function Badge({
  tone = "ink",
  className = "",
  children,
}: {
  tone?: "ink" | "accent" | "ok" | "stop" | "off";
  className?: string;
  children: React.ReactNode;
}) {
  const tones = {
    ink: "border-ink text-ink bg-surface",
    accent: "border-accent text-accent bg-surface",
    ok: "bg-[#DCFCE7] text-[#166534] border-[#166534]",
    stop: "border-stop text-stop bg-surface",
    off: "border-hair text-mute bg-paper",
  }[tone];
  return (
    <span
      className={`inline-flex items-center gap-1 border-2 px-2 py-0.5 font-mono text-xs font-bold leading-[1.4] uppercase ${tones} ${className}`}
    >
      {children}
    </span>
  );
}

export function Dialog({
  open,
  onClose,
  title,
  maxWidth = "max-w-xl",
  children,
}: {
  open: boolean;
  onClose: () => void;
  title: string;
  maxWidth?: string;
  children: React.ReactNode;
}) {
  if (!open) return null;
  return (
    <div
      className="fixed inset-0 z-50 flex items-center justify-center bg-ink/80 backdrop-blur-[4px] p-4"
      onMouseDown={(e) => {
        if (e.target === e.currentTarget) onClose();
      }}
    >
      <div
        role="dialog"
        aria-modal="true"
        aria-label={title}
        className={`w-full ${maxWidth} rounded-none border-3 border-ink bg-surface text-ink`}
      >
        <div className="flex items-center justify-between border-b-3 border-ink bg-ink px-4 py-3 text-paper">
          <h2 className="label text-sm">{title}</h2>
          <button
            type="button"
            onClick={onClose}
            className="px-2 py-1 font-mono text-xs font-bold uppercase tracking-[0.1em] text-paper hover:bg-accent cursor-pointer"
          >
            Close
          </button>
        </div>
        <div className="p-4 max-h-[80vh] overflow-y-auto">{children}</div>
      </div>
    </div>
  );
}
