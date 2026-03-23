from enum import Enum

class Command(Enum):
    TRIGGER_ALERT = 'ch.demp.alert.start'
    CONFIRM_ALERT = 'ch.demp.alert.confirm'
    CANCEL_ALERT = 'ch.demp.alert.cancel'
    FORWARD_ALERT = 'ch.demp.alert.forward'
    STOP_ALERT = 'ch.demp.alert.stop'
    UPDATE_ALERT = 'ch.demp.alert.update'
    POKE = 'ch.demp.sis.poke'
    YES = 'yes'
    NO = 'no'
