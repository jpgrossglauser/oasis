from enum import Enum

class ZoneType(Enum):
    ACTUAL = 'actual'
    VIRTUAL = 'virtual'
        
class ZoneAccess(Enum):
    PUBLIC = 'public'
    PRIVATE = 'invite'

class ZoneVisibility(Enum):
    PUBLIC = 'public'
    PRIVATE = 'private'
    
class ZoneMetadata(Enum):
    TYPE = 'type'
    VISIBILITY = 'visibility'
    ACCES = 'access'
    LATITUDE = 'latitude'
    LONGITUDE = 'longitude'
    LENGTH = 'length'
    WIDTH = 'width'
    PERIMETER = 'perimeter'
    AREA = 'area' 

