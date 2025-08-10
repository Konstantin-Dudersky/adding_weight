Загрузить на Rpi:

```sh
cross build --target="aarch64-unknown-linux-gnu" --release; scp target/aarch64-unknown-linux-gnu/release/rpi user@target:/home/user/

cross --offline build --target="armv7-unknown-linux-gnueabihf" --release ; scp target/armv7-unknown-linux-gnueabihf/release/service_rpi root@target:/root
```

Запустить influxdb на целевой системе:

```
influxdb3 serve --node-id host01 --object-store memory
```


```bash
SLINT_KMS_ROTATION=180 /home/user/rpi
```

SLINT_KMS_ROTATION=180 можно добавить в .bashrc:

```
echo "export SLINT_KMS_ROTATION=180" >> ~/.bashrc
```
