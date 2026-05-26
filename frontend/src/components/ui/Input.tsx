import { forwardRef, useId } from 'react'
import { cn } from '../../lib/utils'

// ── Tipos públicos ────────────────────────────────────────────────────────────

export type InputSize  = 'sm' | 'md' | 'lg'
export type InputState = 'default' | 'error' | 'success'

export interface InputProps
  extends React.InputHTMLAttributes<HTMLInputElement> {
  /** Label acessível renderizado acima do campo. */
  label?: string
  /** Texto auxiliar exibido abaixo do campo (substituído por errorMessage). */
  hint?: string
  /** Mensagem de erro — ativa o estado error automaticamente. */
  errorMessage?: string
  /** Estado visual. Inferido de errorMessage quando presente. @default 'default' */
  state?: InputState
  /** Altura e tipografia do campo. @default 'md' */
  inputSize?: InputSize
  /** Ícone/elemento à esquerda do campo (ex.: SearchIcon). */
  leftIcon?: React.ReactNode
  /** Ícone/elemento à direita do campo (ex.: EyeIcon). */
  rightIcon?: React.ReactNode
  /** Expande o campo para 100% da largura do container. */
  fullWidth?: boolean
}

// ── Mapas de variante ─────────────────────────────────────────────────────────

const stateMap: Record<InputState, string> = {
  default: cn(
    'border-gray-300 text-stellar-dark placeholder:text-stellar-gray/70',
    'hover:border-stellar-blue',
    'focus:border-stellar-blue focus:ring-2 focus:ring-stellar-blue/20',
  ),
  error: cn(
    'border-error text-stellar-dark placeholder:text-stellar-gray/70',
    'hover:border-error/80',
    'focus:border-error focus:ring-2 focus:ring-error/20',
  ),
  success: cn(
    'border-success text-stellar-dark placeholder:text-stellar-gray/70',
    'hover:border-success/80',
    'focus:border-success focus:ring-2 focus:ring-success/20',
  ),
}

const sizeMap: Record<InputSize, string> = {
  sm: 'h-8  px-2.5 text-sm   rounded-sm',
  md: 'h-10 px-3   text-base rounded-md',
  lg: 'h-12 px-4   text-lg   rounded-lg',
}

// Ícone de feedback anexado ao lado direito nos estados error/success
const stateIcon: Partial<Record<InputState, React.ReactNode>> = {
  error: (
    <svg className="w-4 h-4 text-error shrink-0" viewBox="0 0 20 20" fill="currentColor" aria-hidden="true">
      <path fillRule="evenodd" d="M18 10a8 8 0 11-16 0 8 8 0 0116 0zm-7 4a1 1 0 11-2 0 1 1 0 012 0zm-1-9a1 1 0 00-1 1v4a1 1 0 102 0V6a1 1 0 00-1-1z" clipRule="evenodd" />
    </svg>
  ),
  success: (
    <svg className="w-4 h-4 text-success shrink-0" viewBox="0 0 20 20" fill="currentColor" aria-hidden="true">
      <path fillRule="evenodd" d="M10 18a8 8 0 100-16 8 8 0 000 16zm3.707-9.293a1 1 0 00-1.414-1.414L9 10.586 7.707 9.293a1 1 0 00-1.414 1.414l2 2a1 1 0 001.414 0l4-4z" clipRule="evenodd" />
    </svg>
  ),
}

// ── Componente ────────────────────────────────────────────────────────────────

const Input = forwardRef<HTMLInputElement, InputProps>(
  (
    {
      label,
      hint,
      errorMessage,
      state        = 'default',
      inputSize    = 'md',
      leftIcon,
      rightIcon,
      fullWidth    = false,
      id: idProp,
      disabled,
      className,
      ...props
    },
    ref,
  ) => {
    const autoId       = useId()
    const id           = idProp ?? autoId
    const resolvedState = errorMessage ? 'error' : state
    const descId       = `${id}-desc`
    const hasDesc      = !!(hint || errorMessage)

    // Ícone da direita: prop explícita > ícone de estado automático
    const rightContent = rightIcon ?? stateIcon[resolvedState]

    return (
      <div className={cn('flex flex-col gap-1', fullWidth ? 'w-full' : 'inline-flex')}>

        {/* Label */}
        {label && (
          <label
            htmlFor={id}
            className="text-sm font-medium text-stellar-dark select-none"
          >
            {label}
          </label>
        )}

        {/* Campo + ícones */}
        <div className="relative flex items-center">
          {leftIcon && (
            <span
              className="absolute left-3 flex items-center text-stellar-gray pointer-events-none"
              aria-hidden="true"
            >
              {leftIcon}
            </span>
          )}

          <input
            ref={ref}
            id={id}
            disabled={disabled}
            aria-describedby={hasDesc ? descId : undefined}
            aria-invalid={resolvedState === 'error' || undefined}
            className={cn(
              'w-full bg-stellar-white border',
              'transition-colors duration-150 outline-none appearance-none',
              'disabled:opacity-50 disabled:cursor-not-allowed disabled:bg-gray-50',
              stateMap[resolvedState],
              sizeMap[inputSize],
              leftIcon  && 'pl-9',
              rightContent && 'pr-9',
              className,
            )}
            {...props}
          />

          {rightContent && (
            <span
              className="absolute right-3 flex items-center pointer-events-none"
              aria-hidden="true"
            >
              {rightContent}
            </span>
          )}
        </div>

        {/* Hint / erro */}
        {hasDesc && (
          <p
            id={descId}
            className={cn(
              'text-xs',
              resolvedState === 'error'   && 'text-error',
              resolvedState === 'success' && 'text-success',
              resolvedState === 'default' && 'text-stellar-gray',
            )}
          >
            {errorMessage ?? hint}
          </p>
        )}
      </div>
    )
  },
)

Input.displayName = 'Input'
export { Input }
