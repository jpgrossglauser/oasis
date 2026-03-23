from enum import Enum

class EventType(Enum):
    CH_DEMP_ALERT = "ch.demp.event.alert"
    CH_DEMP_DEVICE = 'ch.demp.event.device'
    CH_DEMP_ENTITY = 'ch.demp.event.entity'
    CH_DEMP_ZONE = 'ch.demp.event.zone'