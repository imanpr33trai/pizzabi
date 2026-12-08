export type UserRole = 'CUSTOMER' | 'KITCHEN_STAFF' | 'OWNER';

export type SizeCode = 'REGULAR' | 'MEDIUM' | 'LARGE';

export type FulfillmentType = 'DELIVERY' | 'PICKUP';

export type ScheduleType = 'ASAP' | 'SCHEDULED';

export type PaymentMethod = 'ONLINE_RAZORPAY' | 'COD';

export type PaymentStatus =
  | 'PENDING'
  | 'CAPTURED'
  | 'COD_PENDING'
  | 'COD_COLLECTED'
  | 'REFUNDED'
  | 'FAILED';

export type OrderStatus =
  | 'PLACED'
  | 'ACCEPTED'
  | 'PREPARING'
  | 'READY'
  | 'OUT_FOR_DELIVERY'
  | 'COMPLETED'
  | 'CANCELLED';

export type DiscountType = 'PERCENT_BPS' | 'FLAT_PAISE';

export type InventoryReason =
  | 'ORDER_COMMIT'
  | 'ORDER_CANCEL_RESTORE'
  | 'RESTOCK'
  | 'MANUAL_ADJUST';

export type NavTab =
  | 'menu'
  | 'cart'
  | 'orders'
  | 'kds'
  | 'owner'
  | 'account';

export interface UserAccount {
  id: string;
  name: string;
  email: string;
  phone: string;
  role: UserRole;
  emailVerified: boolean;
}

export interface Category {
  id: string;
  name: string;
  slug: string;
  sortOrder: number;
}

export interface ProductSize {
  id: string;
  code: SizeCode;
  label: string;
  slices: number;
  basePricePaise: number;
  isAvailable: boolean;
}

export interface CrustOption {
  id: string;
  name: string;
  description: string;
  extraPricePaise: number;
  isDefault: boolean;
  isAvailable: boolean;
}

export interface CheeseOption {
  id: string;
  name: string;
  extraPricePaise: number;
  isDefault: boolean;
  isAvailable: boolean;
}

export interface SauceOption {
  id: string;
  name: string;
  extraPricePaise: number;
  isDefault: boolean;
  isAvailable: boolean;
}

export interface ToppingOption {
  id: string;
  name: string;
  isVeg: boolean;
  extraPricePaise: number;
  isStandardDefault?: boolean;
  isAvailable: boolean;
  ingredientId?: string;
}

export interface Product {
  id: string;
  categoryId: string;
  name: string;
  subtitle: string;
  description: string;
  imageUrl: string;
  isVeg: boolean;
  isCustomizable: boolean;
  allowsHalfAndHalf: boolean;
  halfAndHalfSurchargePaise: number;
  isAvailable: boolean;
  isFeatured?: boolean;
  prepMinutes: number;
  basePricePaise: number;
  sizes: ProductSize[];
  crusts: CrustOption[];
  cheeses: CheeseOption[];
  sauces: SauceOption[];
  standardToppings: ToppingOption[];
  extraToppings: ToppingOption[];
  recipeIngredients: Array<{ ingredientId: string; unitsPerItem: number }>;
}

export interface HalfAndHalfSelection {
  leftProductId: string;
  leftProductName: string;
  leftBasePricePaise: number;
  leftToppingIds: string[];
  rightProductId: string;
  rightProductName: string;
  rightBasePricePaise: number;
  rightToppingIds: string[];
}

export interface PizzaConfiguration {
  sizeId?: string;
  crustId?: string;
  cheeseId?: string;
  sauceId?: string;
  removedStandardToppingIds: string[];
  addedStandardToppingIds: string[];
  extraToppingIds: string[];
  halfAndHalf?: HalfAndHalfSelection | null;
  specialInstructions: string;
}

export interface CartItem {
  id: string;
  productId: string;
  quantity: number;
  config: PizzaConfiguration;
  addedAt: number;
}

export interface Coupon {
  id: string;
  code: string;
  title: string;
  description: string;
  discountType: DiscountType;
  discountValue: number; // bps if PERCENT_BPS, paise if FLAT_PAISE
  minOrderPaise: number;
  maxDiscountPaise: number | null;
  isActive: boolean;
}

export interface DeliveryZone {
  id: string;
  name: string;
  pincodes: string[];
  deliveryFeePaise: number;
  minOrderPaise: number;
  etaMinutes: number;
  isActive: boolean;
}

export interface ScheduledSlot {
  id: string;
  label: string;
  windowStartIst: string;
  windowEndIst: string;
  maxCapacity: number;
  bookedCount: number;
  isActive: boolean;
}

export interface SavedAddress {
  id: string;
  label: string;
  recipientName: string;
  phone: string;
  line1: string;
  landmark: string;
  pincode: string;
  isDefault: boolean;
}

export interface RestaurantSettings {
  restaurantName: string;
  tagline: string;
  isAcceptingOrders: boolean;
  taxBps: number;
  timezone: string;
  pickupEtaMinutes: number;
  pickupAddress: string;
}

export interface OrderQuote {
  subtotalPaise: number;
  discountPaise: number;
  taxableSubtotalPaise: number;
  taxBps: number;
  taxPaise: number;
  cgstPaise: number;
  sgstPaise: number;
  deliveryFeePaise: number;
  grandTotalPaise: number;
  appliedCoupon: Coupon | null;
  couponError: string | null;
  matchedZone: DeliveryZone | null;
  serviceabilityError: string | null;
  isCheckoutAllowed: boolean;
}

export interface OrderLineSnapshot {
  id: string;
  productId: string;
  productName: string;
  isVeg: boolean;
  quantity: number;
  unitPricePaise: number;
  lineTotalPaise: number;
  summaryText: string;
  config: PizzaConfiguration;
  priceBreakdown: Array<{ label: string; amountPaise: number }>;
}

export interface Order {
  id: string;
  orderNumber: string;
  customerId: string;
  customerName: string;
  customerPhone: string;
  status: OrderStatus;
  fulfillmentType: FulfillmentType;
  scheduleType: ScheduleType;
  scheduledSlotId: string | null;
  scheduledSlotLabel: string | null;
  deliveryAddress: SavedAddress | null;
  paymentMethod: PaymentMethod;
  paymentStatus: PaymentStatus;
  razorpayPaymentId?: string;
  couponCode: string | null;
  subtotalPaise: number;
  discountPaise: number;
  taxPaise: number;
  cgstPaise: number;
  sgstPaise: number;
  deliveryFeePaise: number;
  grandTotalPaise: number;
  isPriority: boolean;
  items: OrderLineSnapshot[];
  createdAt: number;
  updatedAt: number;
  statusHistory: Array<{
    status: OrderStatus;
    timestamp: number;
    actorRole: UserRole;
    note?: string;
  }>;
}

export interface InventoryIngredient {
  id: string;
  name: string;
  unit: string;
  stockQty: number;
  lowStockThreshold: number;
  updatedAt: number;
}

export interface InventoryLedgerEntry {
  id: string;
  ingredientId: string;
  ingredientName: string;
  deltaQty: number;
  reason: InventoryReason;
  orderNumber?: string;
  actorName: string;
  note: string;
  createdAt: number;
}

export interface AppNotification {
  id: string;
  recipientRole: UserRole | 'ALL';
  title: string;
  body: string;
  orderId?: string;
  createdAt: number;
  isRead: boolean;
}

export interface AuditLogEntry {
  id: string;
  actorRole: UserRole;
  actorName: string;
  action: string;
  target: string;
  detail: string;
  createdAt: number;
}

export interface NotificationPrefs {
  orderUpdates: boolean;
  kitchenChime: boolean;
  promotionalOffers: boolean;
}
