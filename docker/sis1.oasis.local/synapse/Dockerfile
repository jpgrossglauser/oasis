FROM matrixdotorg/synapse:latest
# No COPY of homeserver.yaml — it is bind-mounted at runtime so the volume
# does not shadow a baked-in file. The entrypoint script handles first-run
# key generation before Synapse starts.
COPY entrypoint.sh /entrypoint.sh
RUN chmod +x /entrypoint.sh
ENTRYPOINT ["/entrypoint.sh"]
