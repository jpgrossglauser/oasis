from enum import Enum

class EntityType(Enum):
    INDIVIDUAL = 'individual'
    ORGANIZATION = 'organization'
    SOFTWARE = 'software'
    HARDWARE = 'hardware'

class EntityMetadata(Enum):
    TYPE = 'type'
    VERIFIED = 'verified'
    