import { forwardRef } from 'react'
import { cn } from '../../lib/utils'

// ── Tipos públicos ────────────────────────────────────────────────────────────

export type CardVariant = 'default' | 'elevated' | 'bordered' | 'stellar'
export type CardPadding = 'none' | 'sm' | 'md' | 'lg'

export interface CardProps extends React.HTMLAttributes<HTMLDivElement> {
  /** Estilo visual do card. @default 'default' */
  variant?: CardVariant
  /** Padding interno. @default 'md' */
  padding?: CardPadding
}

// ── Mapas de variante ─────────────────────────────────────────────────────────

const variantMap: Record<CardVariant, string> = {
  default:  'bg-stellar-white border border-gray-200',
  elevated: 'bg-stellar-white border border-gray-200 shadow-md',
  bordered: 'bg-stellar-white border-2 border-stellar-blue',
  stellar:  cn(
    'bg-stellar-blue-lt',
    'border border-stellar-blue/20',
    'shadow-sm shadow-stellar-blue/10',
  ),
}

const paddingMap: Record<CardPadding, string> = {
  none: '',
  sm:   'p-3',
  md:   'p-5',
  lg:   'p-8',
}

// ── Card root ─────────────────────────────────────────────────────────────────

const CardRoot = forwardRef<HTMLDivElement, CardProps>(
  ({ variant = 'default', padding = 'md', className, children, ...props }, ref) => (
    <div
      ref={ref}
      className={cn(
        'rounded-lg overflow-hidden',
        variantMap[variant],
        paddingMap[padding],
        className,
      )}
      {...props}
    >
      {children}
    </div>
  ),
)
CardRoot.displayName = 'Card'

// ── Card.Header ───────────────────────────────────────────────────────────────

export interface CardHeaderProps extends React.HTMLAttributes<HTMLDivElement> {}

const CardHeader = forwardRef<HTMLDivElement, CardHeaderProps>(
  ({ className, children, ...props }, ref) => (
    <div
      ref={ref}
      className={cn(
        'flex items-start justify-between gap-2 mb-3',
        className,
      )}
      {...props}
    >
      {children}
    </div>
  ),
)
CardHeader.displayName = 'Card.Header'

// ── Card.Title ────────────────────────────────────────────────────────────────

export interface CardTitleProps extends React.HTMLAttributes<HTMLHeadingElement> {}

const CardTitle = forwardRef<HTMLHeadingElement, CardTitleProps>(
  ({ className, children, ...props }, ref) => (
    <h3
      ref={ref}
      className={cn(
        'text-base font-semibold text-stellar-dark leading-snug',
        className,
      )}
      {...props}
    >
      {children}
    </h3>
  ),
)
CardTitle.displayName = 'Card.Title'

// ── Card.Body ─────────────────────────────────────────────────────────────────

export interface CardBodyProps extends React.HTMLAttributes<HTMLDivElement> {}

const CardBody = forwardRef<HTMLDivElement, CardBodyProps>(
  ({ className, children, ...props }, ref) => (
    <div
      ref={ref}
      className={cn('text-stellar-gray text-sm leading-relaxed', className)}
      {...props}
    >
      {children}
    </div>
  ),
)
CardBody.displayName = 'Card.Body'

// ── Card.Footer ───────────────────────────────────────────────────────────────

export interface CardFooterProps extends React.HTMLAttributes<HTMLDivElement> {}

const CardFooter = forwardRef<HTMLDivElement, CardFooterProps>(
  ({ className, children, ...props }, ref) => (
    <div
      ref={ref}
      className={cn(
        'flex items-center gap-2 mt-4 pt-4 border-t border-gray-100',
        className,
      )}
      {...props}
    >
      {children}
    </div>
  ),
)
CardFooter.displayName = 'Card.Footer'

// ── Compound export ───────────────────────────────────────────────────────────

/**
 * Card composto com sub-componentes:
 * @example
 * <Card variant="stellar">
 *   <Card.Header>
 *     <Card.Title>Saldo</Card.Title>
 *   </Card.Header>
 *   <Card.Body>100 BAGU</Card.Body>
 *   <Card.Footer><Button size="sm">Transferir</Button></Card.Footer>
 * </Card>
 */
const Card = Object.assign(CardRoot, {
  Header: CardHeader,
  Title:  CardTitle,
  Body:   CardBody,
  Footer: CardFooter,
})

export { Card }
