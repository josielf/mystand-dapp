import { forwardRef } from 'react'
import { cn } from '../../lib/utils'

// ── Tipos públicos ────────────────────────────────────────────────────────────

export type ButtonVariant = 'primary' | 'secondary' | 'outline' | 'ghost' | 'danger'
export type ButtonSize    = 'sm' | 'md' | 'lg'

export interface ButtonProps
  extends React.ButtonHTMLAttributes<HTMLButtonElement> {
  /** Aparência visual do botão. @default 'primary' */
  variant?: ButtonVariant
  /** Altura e padding do botão. @default 'md' */
  size?: ButtonSize
  /** Exibe spinner e desabilita interação durante carregamento. */
  isLoading?: boolean
  /** Expande o botão para 100% da largura do container. */
  fullWidth?: boolean
}

// ── Mapas de variante ─────────────────────────────────────────────────────────

const variantMap: Record<ButtonVariant, string> = {
  primary: cn(
    'bg-stellar-blue text-stellar-white border border-stellar-blue',
    'hover:bg-stellar-blue-mid hover:border-stellar-blue-mid',
    'focus-visible:ring-2 focus-visible:ring-stellar-blue focus-visible:ring-offset-2',
    'disabled:bg-stellar-gray disabled:border-stellar-gray',
  ),
  secondary: cn(
    'bg-stellar-blue-lt text-stellar-blue border border-stellar-blue-lt',
    'hover:border-stellar-blue',
    'focus-visible:ring-2 focus-visible:ring-stellar-blue focus-visible:ring-offset-2',
    'disabled:text-stellar-gray disabled:bg-stellar-gray/10 disabled:border-transparent',
  ),
  outline: cn(
    'bg-transparent text-stellar-blue border border-stellar-blue',
    'hover:bg-stellar-blue-lt',
    'focus-visible:ring-2 focus-visible:ring-stellar-blue focus-visible:ring-offset-2',
    'disabled:text-stellar-gray disabled:border-stellar-gray',
  ),
  ghost: cn(
    'bg-transparent text-stellar-gray border border-transparent',
    'hover:bg-stellar-blue-lt hover:text-stellar-blue',
    'focus-visible:ring-2 focus-visible:ring-stellar-blue focus-visible:ring-offset-2',
    'disabled:text-stellar-gray/50',
  ),
  danger: cn(
    'bg-error text-stellar-white border border-error',
    'hover:opacity-90',
    'focus-visible:ring-2 focus-visible:ring-error focus-visible:ring-offset-2',
    'disabled:opacity-50',
  ),
}

const sizeMap: Record<ButtonSize, string> = {
  sm: 'h-8  px-3   text-sm   rounded-sm gap-1.5',
  md: 'h-10 px-4   text-base rounded-md gap-2',
  lg: 'h-12 px-6   text-lg   rounded-lg gap-2.5',
}

// ── Componente ────────────────────────────────────────────────────────────────

const Button = forwardRef<HTMLButtonElement, ButtonProps>(
  (
    {
      variant    = 'primary',
      size       = 'md',
      isLoading  = false,
      fullWidth  = false,
      disabled,
      className,
      children,
      ...props
    },
    ref,
  ) => (
    <button
      ref={ref}
      disabled={disabled || isLoading}
      aria-busy={isLoading || undefined}
      className={cn(
        // base
        'inline-flex items-center justify-center font-medium',
        'transition-colors duration-150 cursor-pointer outline-none',
        'disabled:cursor-not-allowed disabled:opacity-60',
        variantMap[variant],
        sizeMap[size],
        fullWidth && 'w-full',
        className,
      )}
      {...props}
    >
      {isLoading && (
        <svg
          className="animate-spin h-4 w-4 shrink-0"
          xmlns="http://www.w3.org/2000/svg"
          fill="none"
          viewBox="0 0 24 24"
          aria-hidden="true"
        >
          <circle
            className="opacity-25"
            cx="12" cy="12" r="10"
            stroke="currentColor" strokeWidth="4"
          />
          <path
            className="opacity-75"
            fill="currentColor"
            d="M4 12a8 8 0 018-8V0C5.373 0 0 5.373 0 12h4z"
          />
        </svg>
      )}
      {children}
    </button>
  ),
)

Button.displayName = 'Button'
export { Button }
