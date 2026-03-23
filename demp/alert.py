from enum import Enum, auto

class AlertLevel(Enum):
    HIGH = auto()
    MEDIUM = auto()
    LOW = auto()

class AlertStatus(Enum):
    TRIGGERED = auto()
    ONGOING = auto()
    CANCELLED = auto()
    OVER = auto()
    ESCALATED = auto()
    DEESCALATED = auto()

class AlertType(Enum):
    TEST_ALERT = 'ch.demp.alert.type.test'

class AlertVisibility(Enum):
    ZONE = 'ch.demp.alert.visibility.zone'
    SYSTEM = 'ch.demp.alert.visibility.system'
    FEDERATED = 'ch.demp.alert.visibility.federated'
    OPEN = 'ch.demp.alert.visibility.open'


    
