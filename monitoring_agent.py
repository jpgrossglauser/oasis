#!/usr/bin/env python3

import os
import asyncio
import argparse
from dotenv import load_dotenv
from demp.agent import MonitoringAgent

load_dotenv()

async def main(url, username, password):   
    agent = MonitoringAgent(url=url, user=username)
    await agent.login(password=password)
    await agent.listen()

if __name__ == "__main__":
    parser = argparse.ArgumentParser(description="MonitoringAgent")
    parser.add_argument('--url', required=True, help='URL du SIS')
    parser.add_argument('--username', type=str, default='monitoringagent', required=False, help="Nom d'utilisateur (localpart exlusivement)")
    parser.add_argument('--password', type=str, default='testcode', required=False, help='Mot de passe')

    args = parser.parse_args()

    asyncio.run(main(args.url, args.username, args.password))

