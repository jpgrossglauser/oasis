#!/usr/bin/env python3

import asyncio
import argparse
from dotenv import load_dotenv
from demp.agent import TestAgent
from demp.alert import AlertType, AlertVisibility

load_dotenv()

async def main(url, username, password, zone_id, alert_type, alert_visibility):   
    agent = TestAgent(url=url, user=username)
    await agent.login(password=password)
    await agent.start(type=alert_type, visibility=alert_visibility, zone_id=zone_id)
    await agent.listen()

if __name__ == "__main__":
    parser = argparse.ArgumentParser(description="TestAgent")
    parser.add_argument('--url', type=str, required=True, help='URL du SIS TestAgent')
    parser.add_argument('--username', type=str, default='testagent', required=False, help="Nom d'utilisateur (localpart exlusivement)")
    parser.add_argument('--password', type=str, default='testcode', required=False, help='Mot de passe')
    parser.add_argument('--zone-id', type=str, dest='zone_id', required=True, help='ID de la zone de sûreté')
    parser.add_argument('--alert-type', dest="alert_type", type=str, required=False, default=AlertType.TEST_ALERT.value)
    parser.add_argument('--alert-visibility', dest="alert_visibility", type=str, required=False, default=AlertVisibility.ZONE.value, choices=[AlertVisibility.ZONE.value, AlertVisibility.SYSTEM.value, AlertVisibility.FEDERATED.value, AlertVisibility.OPEN.value])

    args = parser.parse_args()

    asyncio.run(main(args.url, args.username, args.password, args.zone_id, args.alert_type, args.alert_visibility))
