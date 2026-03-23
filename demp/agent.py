from nio import AsyncClient, RoomMessageText, MatrixRoom, UnknownEvent, LoginResponse, RoomGetStateEventResponse
import time
import uuid
import aioconsole
import asyncio
import requests
import time
import os
import datetime
import re
from rich.console import Console
from rich.text import Text
from rich.panel import Panel
from demp.command import Command
from demp.device import DeviceType
from demp.event import EventType
from demp.alert import AlertStatus, AlertType, AlertVisibility


console = Console()

def clear():
    if os.name == 'nt':
        os.system('cls')  # Windows
    else:
        os.system('clear') # UNIX-like

class AsyncInput:
    lock = asyncio.Lock()

    @classmethod
    async def get(cls, prompt):
        async with cls.lock:
            return await aioconsole.ainput(prompt)
        
class Agent(AsyncClient):
    def __init__(self, url, user):
        self.url = url
        super().__init__(url, user)

    async def on_message(self, room: MatrixRoom, event: RoomMessageText):
        print(f"{event.body} tells {event.sender} to {self.user_id} in {room.room_id}\n", flush=True)

    async def on_poke(self, zone: MatrixRoom, event: RoomMessageText):
        if event.server_timestamp / 1000 >= int(time.time()):
            if 'command' in event.source['content']:           
                if event.source['content']['command'] == Command.POKE.value:
                    if event.sender != self.user_id:
                        pass

    async def listen(self):
        self.add_event_callback(self.on_message, RoomMessageText)
        self.add_event_callback(self.on_poke, RoomMessageText)
        await self.sync_forever(timeout=30000)
        await self.close()

class AlertAgent(Agent):    
    async def on_message(self, room: MatrixRoom, event: RoomMessageText):
        """Gestion des messages d'alerte DEMP."""  
        if event.server_timestamp / 1000 >= int(time.time()):
            if 'command' in event.source['content']:
                if event.source['content']['command'] == Command.TRIGGER_ALERT.value:
                    """Déclenchement d'une alerte.""" 
                    if 'id' not in event.source['content']:
                        raise KeyError("'id' manquant")                        
                    # Identifiant de l'alerte
                    id = event.source['content']['id'] 

                    if 'zone' not in event.source['content']:
                        raise KeyError("'zone' manquant")   
                    # Zone de sûreté dans laquelle l'alerte est déclanchée.
                    zone = event.source['content']['zone']

                    if 'entity' not in event.source['content']:
                        raise KeyError("'entity' manquant") 
                    # Entité à l'origine du déclenchement de l'alerte
                    entity = event.source['content']['entity']
                                      
                    if 'device' not in event.source['content']:         
                        raise KeyError("'device' manquant")
                    # Appareil utilisé par l'entité pour déclancher l'alerte
                    device = event.source['content']['device']

                    if 'type' not in event.source['content']:
                        raise KeyError("'type' manquant") 
                    # Type d'alerte
                    type =  event.source['content']['type']
                    
                    if 'visibility' not in event.source['content']:   
                        raise KeyError("'visibility' manquant")            
                    # Visibilité de l'alerte
                    visibility = event.source['content']['visibility']

                    # Domaine SIS
                    if 'domain' not in event.source['content']:   
                        raise KeyError("'domain' manquant")                       
                    domain = event.source['content']['domain']
                    
                    # State event
                    content = {
                        "id": id,
                        "entity": entity,
                        "device": device,
                        "zone": zone,
                        "domain": domain,
                        "type": type,
                        "visibility": visibility,
                        "status": AlertStatus.TRIGGERED.value
                    }
              
                    joined_zones = self.rooms
                        
                    # L'alerte sera propagée exclusivement dans la zone où elle a été déclenchée.
                    current_domain = self.my.user_id.split(':')[1]
                    if visibility == AlertVisibility.ZONE.value:
                        if domain == current_domain:
                            await self.room_put_state(room_id=zone, event_type=EventType.CH_DEMP_ALERT.value, state_key=id, content=content)
                        return

                    # L'alerte sera propagée à toutes les zones du SIS dans lequel se trouve l'Agent d'alerte.
                    if visibility == AlertVisibility.SYSTEM.value:
                        for zone_id in joined_zones:
                            current_system_domain = zone_id.split(':')[1]
                            if current_domain == current_system_domain:
                                await self.room_put_state(room_id=zone_id, event_type=EventType.CH_DEMP_ALERT.value, state_key=id, content=content)
                        return
                    
                    # L'alerte sera propagée exclusivement dans la zone où elle a été déclenchée ET visible à tous les Agents d'alerte fédérés se trouvant dans ladite zone.
                    if visibility == AlertVisibility.FEDERATED.value:
                        await self.room_put_state(room_id=zone, event_type=EventType.CH_DEMP_ALERT.value, state_key=id, content=content)
                        return
                    
                    # L'alerte sera propagée à toutes les zones du SIS et visible à tous les Agents d'alerte fédérés se trouvant dans l'une de ces zones.
                    if visibility == AlertVisibility.OPEN.value:
                        for zone_id in joined_zones:
                            response = await self.room_put_state(room_id=zone_id, event_type=EventType.CH_DEMP_ALERT.value, state_key=id, content=content)
                        return
                 
    async def on_demp_event(self, zone: MatrixRoom, event: UnknownEvent):
        """Gestion des événements DEMP."""
        if event.server_timestamp / 1000 >= int(time.time()):
            if event.source['type'] == EventType.CH_DEMP_ALERT.value:
                current_domain = self.my.user_id.split(':')[1]
                if event.source['content']['visibility'] == AlertVisibility.ZONE.value:
                    if event.source['content']['domain'] == current_domain:
                        # Alerte de zone
                        print(f'Alerte de zone')
                        await self.confirm_alert(zone, event)
                elif event.source['content']['visibility'] == AlertVisibility.SYSTEM.value:
                        if event.source['content']['domain'] == current_domain:
                            # Alert système
                            print(f'Alerte système')
                            await self.confirm_alert(zone, event) 
                elif event.source['content']['visibility'] == AlertVisibility.FEDERATED.value:
                    # Alerte fédérée
                    print(f'Alerte fédérée')
                    if event.source['content']['domain'] != current_domain:
                        # Le(s) agent(s) d'alerte fédérés présents dans la zone signalent qu'ils vont transférer l'alarme à leur SIS respectif.
                        response = await self.room_send(zone.room_id, "m.room.message", {
                            "msgtype": "m.text",
                            "body": f"{Command.FORWARD_ALERT.name}",
                            "command": Command.FORWARD_ALERT.value,
                            "time": int(time.time())
                        })        

                        # Forwarding effectif
                        response = await self.room_send(zone.room_id, "m.room.message", {
                                "msgtype": "m.text",
                                "body": Command.TRIGGER_ALERT.name,
                                "id": str(uuid.uuid4()),
                                "zone": zone.room_id,
                                "entity": self.my.user_id,
                                "device": self.my.device_id,
                                "domain": self.my.user_id.split(':')[1],
                                "command": Command.TRIGGER_ALERT.value,
                                "type": event.source['content']['type'],
                                "visibility": AlertVisibility.SYSTEM.value
                            }
                        )
                                                           
                elif event.source['content']['visibility'] == AlertVisibility.OPEN.value:
                    # Alerte ouverte
                    print(f'Alerte ouverte')
                    response = await self.room_send(zone.room_id, "m.room.message", {
                        "msgtype": "m.text",
                        "body": f"{Command.FORWARD_ALERT.name}",
                        "command": Command.FORWARD_ALERT.value,
                        "time": int(time.time())
                    })        

                    # Forwarding effectif
                    response = await self.room_send(zone.room_id, "m.room.message", {
                            "msgtype": "m.text",
                            "body": Command.TRIGGER_ALERT.name,
                            "id": str(uuid.uuid4()),
                            "zone": zone.room_id,
                            "entity": self.my.user_id,
                            "device": self.my.device_id,
                            "domain": self.my.user_id.split(':')[1],
                            "command": Command.TRIGGER_ALERT.value,
                            "type": event.source['content']['type'],
                            "visibility": AlertVisibility.SYSTEM.value
                        }
                    )                    
                    await self.confirm_alert(zone, event)
            elif event.source['type'] == EventType.CH_DEMP_DEVICE.value:
                pass
            elif event.source['type'] == EventType.CH_DEMP_ENTITY.value:
                pass
            elif event.source['type'] == EventType.CH_DEMP_ZONE.value:
                pass
            else:
                pass

    async def listen(self):
        self.my = await self.whoami()
        self.add_event_callback(self.on_message, RoomMessageText)
        self.add_event_callback(self.on_poke, RoomMessageText)
        self.add_event_callback(self.on_demp_event, UnknownEvent)
        self.sync = await self.sync_forever(timeout=30000)
        await self.close()

    async def get_zone_metadata(self, zone_id, event_type, state_key):          
        response = await self.room_get_state_event(zone_id, event_type, state_key)

        if isinstance(response, RoomGetStateEventResponse):
            return response

    async def get_entities_metadata(self, zone_id):
        response = await self.joined_members(zone_id)
        for member in response.members:
            presence = await self.get_presence(member.user_id)
            if presence.presence == 'online':
                await self.room_send(zone_id, "m.room.message", {
                        "msgtype": "m.text",
                        "body": f"{Command.POKE.name} to {member.user_id}",
                        "command": Command.POKE.value,
                        "dest": member.user_id,
                        "time": int(time.time())
                    }
                ) 

    async def confirm_alert(self, zone: MatrixRoom, event: UnknownEvent):
        response = await self.get_zone_metadata(zone_id=zone.room_id, event_type=EventType.CH_DEMP_ZONE, state_key=zone.room_id)
        await self.get_entities_metadata(zone_id=zone.room_id)
    
        if event.source['content']['type'] == AlertType.TEST_ALERT.value:
            content = {
                "previous": event.source['content'],
                "msgtype": "m.text",
                "body":"Alerte de test en cours",
                "id": str(uuid.uuid4()),
                "command": Command.CONFIRM_ALERT.value
            }
            await self.room_send(room_id=zone.room_id, message_type="m.room.message", content=content)

class TestAgent(Agent):    
    async def on_message(self, zone: MatrixRoom, event: RoomMessageText):
        if event.server_timestamp / 1000 >= int(time.time()):
            if 'command' in event.source['content']:
                if event.source['content']['command'] == Command.POKE: 
                    pass
    
    async def start(self, type, visibility, zone_id):
        entity = await self.whoami()

        # Message de demande de déclenchement d'alerte auprès de l'Alert Agent.
        response = await self.room_send(zone_id, "m.room.message", {
                "msgtype": "m.text",
                "body": Command.TRIGGER_ALERT.name,
                "id": str(uuid.uuid4()),
                "zone": zone_id,
                "entity": entity.user_id,
                "device": entity.device_id,
                "domain": entity.user_id.split(':')[1],
                "command": Command.TRIGGER_ALERT.value,
                "type": type,
                "visibility": visibility
            }
        )

        # Métadonnées de l'appareil au moment du déclenchement de l'alerte.
        content = {
            "zone_id": zone_id,
            "entity_id": entity.user_id, 
            "device_id": entity.device_id, 
            "device_type": DeviceType.ACTIVE.value,
            "x": str("0"),
            "y": str("0"),
            "timestamp": int(time.time())
        } 
        
        # Tranmission des métadonnées sous forme de state event.
        response = await self.room_put_state(room_id=zone_id, event_type=EventType.CH_DEMP_DEVICE.value, state_key=self.user_id, content=content)
        await self.close()
                     
    async def listen(self):
        self.add_event_callback(self.on_message, RoomMessageText)
        await self.sync_forever(timeout=30000)
        await self.close()
 
class MonitoringAgent(Agent):
    async def on_message(self, zone: MatrixRoom, event: RoomMessageText):
        if event.server_timestamp / 1000 >= int(time.time()):
            event_time = datetime.datetime.fromtimestamp(event.source['origin_server_ts'] / 1000)
            
            source = event.source['sender']

            if 'command' in event.source['content']:
                reason = event.source['content']['command']
            else:
                reason = event.source['content']['msgtype']

            # Colorisation du text pour une meilleure lisibilité.
            if 'dest' in event.source['content'] and event.source['content']['dest'] != 'self':
                dest = event.source['content']['dest']
                text = Text()
                text.append(str(event_time), style="bold yellow")
                text.append(": ", style="bold white")
                text.append(source, style="cyan")
                text.append(" ", style="bold white")
                text.append(reason, style="bold white")
                text.append(" ", style="bold white")
                text.append(dest, style="magenta")
                text.append(" ", style="bold white")
                text.append(zone.room_id, style="blue")
            else :
                text = Text()
                text.append(str(event_time), style="bold yellow")
                text.append(": ", style="bold white")
                text.append(source, style="cyan")
                text.append(" ", style="bold white")
                text.append(reason, style="bold white")
                text.append(" ", style="bold white")
                text.append(zone.room_id, style="blue")       

            console.print(text)
            message = text.plain

            # Envoie le message dans un log file
            with open('output.log', 'a') as f:
                f.write(message + '\n')          

    async def listen(self):
        try:
            self.my = await self.whoami()       
            self.add_event_callback(self.on_message, RoomMessageText)

            clear()

            panel = Panel(
                f"Bonjour ! Je suis MonitoringAgent ({self.my.user_id}), l'agent autonome chargé d'inspecter tout ce qu'il se passe dans le Système d'Information de Sûreté. Pour me désactiver, pressez CTRL+C.",
                title="Monitoring Agent",
                border_style="green"
            )

            console.print(panel)

            self.sync = await self.sync_forever(timeout=30000)
        except asyncio.CancelledError:
            print("\nAurevoir.")
        except KeyboardInterrupt:
            await self.close()    
        finally:
            await self.close()     

class GenericAgent(Agent):
    async def on_message(self, zone: MatrixRoom, event: RoomMessageText):
        if event.server_timestamp / 1000 >= int(time.time()):
            if 'command' not in event.source['content']:
                raise KeyError("'command' manquant") 
            
            # L'Agent d'alerte demande à l'entité de confirmer la réception.
            if event.source['content']['command'] == Command.CONFIRM_ALERT.value:
                
                # confirm = await AsyncInput.get(f"{self.user_id}, Avez-vous reçu l'alerte ? [{Command.YES.value} | {Command.NO.value}]: ")
                confirm = Command.YES.value
                
                # Métadonnées DEMP de l'entité au moment de la confirmation.
                content = {
                    "zone_id": zone.room_id,
                    "entity_id": self.user_id, 
                    "device_id": self.device_id, 
                    "device_type": DeviceType.ACTIVE.value,
                    "x": str("5.0"),
                    "y": str("10.0")
                } 

                # State event avec les métadonnées DEMP de l'entité.
                response = await self.room_put_state(room_id=zone.room_id, event_type=EventType.CH_DEMP_DEVICE.value, state_key=self.user_id, content=content)     

                if event.source['sender'] != self.user_id:
                    source = event.source['sender']
                else:
                    # Monodialogue
                    source = 'self'

                if re.match(r"^@alertagent", event.source['sender']):
                    response = await self.room_send(zone.room_id, "m.room.message", {
                            "msgtype": "m.text",
                            "body": Command.YES.name,
                            "command": Command.CONFIRM_ALERT.value,
                            "dest": source
                        } 
                    )
                
                await self.close()
        
    async def on_poke(self, zone: MatrixRoom, event: RoomMessageText):
        """Poke de l'entité pour collecter des informations à usage opérationnel"""
        if event.server_timestamp / 1000 >= int(time.time()):
            if 'command' not in event.source['content']:
                 raise KeyError("'command' manquant") 
             
            if event.source['content']['command'] == Command.POKE.value:
                if event.sender != self.user_id: 
                    if 'dest' not in event.source['content']:
                        raise KeyError("'dest' manquant") 
                    if event.source['content']['dest'] == self.user_id:
                        # Appel direct à l'API requis car le module matrix-nio ne prend pas (encore) en charge ce endpoint.
                        url = f"{self.url}/_matrix/client/r0/user/{self.user_id}/account_data/{EventType.CH_DEMP_ENTITY.value}"

                        response = requests.get(
                            url,
                            headers={
                                "Authorization": f"Bearer {self.access_token}",
                                "Content-Type": "application/json"
                            }
                        )

                        data = response.json()

                        # State event avec les données DEMP de l'entité
                        response = await self.room_put_state(room_id=zone.room_id, event_type=EventType.CH_DEMP_ENTITY.value, state_key=self.user_id, content=data)

                        response = await self.room_send(zone.room_id, "m.room.message", {
                                "msgtype": "m.text",
                                "body": f"{Command.POKE.name} to {event.sender}",
                                "command": Command.POKE.value,
                                "src": self.user_id,
                                "dest": event.sender,
                                "data": data
                            } 
                        )