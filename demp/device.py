from enum import Enum

class DeviceType(Enum):
    ACTIVE = 'active'
    PASSIVE = 'passive'

class DeviceCategory(Enum):
    FIXED = 'fixed'
    MOBILE = 'mobile'
    OBJECT = 'object'

class DeviceMetadata(Enum):
    TYPE = 'type'
    CATEGORY = 'category'
