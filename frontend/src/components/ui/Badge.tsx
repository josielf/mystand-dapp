import { forwardRef } from 'react'
import { cn } from '../../lib/utils'

// ── Tipos públicos ────────────────────────────────────────────────────────────

export type BadgeVariant =
  | 'stellar'   // azul Stellar — identidade da rede
  | 'success'   // verde — confirmado / ativo
  | 'warning'   // amarelo — pendente / atenção
  | 'error'     // vermelho — falha / inativo
  | 'default'   // cinza neutro
  | 'outline'   // contorno sem fundo

export type BadgeSize = 'sm' | 'md'

export interface BadgeProps extends React.HTMLAttributes<HTMLSpanElement> {
  /** Cor semântica do badge. @default 'default' */
  variant?: BadgeVariant
  /** Tamanho do badge. @default 'md' */
  size?: BadgeSize
  /** Exibe um ponto colorido antes do label — útil para status online/offline. */
  dot?: boolean
}

// ── Mapas de variante ─────────────────────────────────────────────────────────

const variantMap: Record<BadgeVariant, string> = {
  stellar: 'bg-stellar-blue-lt  text-stellar-blue     border border-stellar-blue/30',
  success: 'bg-success/10       text-success           border border-success/30',
  warning: 'bg-warning/10       text-warning           border border-warning/30',
  error:   'bg-error/10         text-error             border border-error/30',
  default: 'bg-gray-100         text-stellar-gray      border border-gray-200',
  outline: 'bg-transparent      text-stellar-blue      border border-stellar-blue',
}

const dotMap: Record<BadgeVariant, string> = {
  stellar: 'bg-stellar-blue',
  success: 'bg-success',
  warning: 'bg-warning',
  error:   'bg-error',
  default: 'bg-stellar-gray',
  outline: 'bg-stellar-blue',
}

const sizeMap: Record<BadgeSize, string> = {
  sm: 'px-1.5 py-0.5 text-xs rounded-sm',
  md: 'px-2.5 py-1   text-sm rounded-md',
}

// ── Componente ────────────────────────────────────────────────────────────────

const Badge = forwardRef<HTMLSpanElement, BadgeProps>(
  (
    {
      variant = 'default',
      size    = 'md',
      dot     = false,
      className,
      children,
      ...props
    },
    ref,
  ) => (
    <span
      ref={ref}
      className={cn(
        'inline-flex items-center gap-1.5 font-medium leading-none whitespace-nowrap',
        variantMap[variant],
        sizeMap[size],
        className,
      )}
      {...props}
    >
      {dot && (
        <span
          className={cn('w-1.5 h-1.5 rounded-full shrink-0', dotMap[variant])}
          aria-hidden="true"
        />
      )}
      {children}
    </span>
  ),
)

Badge.displayName = 'Badge'
export { Badge }
