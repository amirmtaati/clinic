import { Slot } from "@radix-ui/react-slot";
import { cva, type VariantProps } from "class-variance-authority";
import type { ComponentPropsWithoutRef } from "react";
import { cn } from "../cn";

const buttonStyles = cva(
  "inline-flex items-center justify-center gap-2 rounded-md font-medium transition-colors focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-focus disabled:pointer-events-none disabled:opacity-50 motion-reduce:transition-none",
  {
    variants: {
      variant: {
        primary: "bg-accent text-fg-on-accent hover:bg-accent-hover",
        secondary:
          "border border-control bg-surface text-fg hover:bg-surface-hover",
        ghost: "text-fg hover:bg-surface-hover",
      },
      size: {
        sm: "h-8 px-3 text-sm",
        md: "h-9 px-4 text-sm",
        lg: "h-11 px-5 text-base",
      },
    },
    defaultVariants: { variant: "primary", size: "md" },
  },
);

type ButtonProps = Omit<
  ComponentPropsWithoutRef<"button">,
  "disabled" | "type"
> &
  VariantProps<typeof buttonStyles> &
  (
    | { asChild: true; disabled?: never; type?: never }
    | {
        asChild?: false;
        disabled?: boolean;
        type?: ComponentPropsWithoutRef<"button">["type"];
      }
  );

export function Button({
  asChild,
  className,
  disabled,
  size,
  type,
  variant,
  ...props
}: ButtonProps) {
  const classes = cn(buttonStyles({ size, variant }), className);

  if (asChild) {
    return <Slot className={classes} {...props} />;
  }

  return (
    <button
      type={type ?? "button"}
      disabled={disabled}
      className={classes}
      {...props}
    />
  );
}
