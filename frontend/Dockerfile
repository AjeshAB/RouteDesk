# Builds the website. self-host/compose.yml starts it.

FROM node:22-bookworm-slim AS build
WORKDIR /src
ENV NEXT_TELEMETRY_DISABLED=1
COPY package.json package-lock.json ./
RUN npm ci
COPY . .
# Next.js stores the address of the API in the build.
ARG API_URL=http://api:8080
ENV API_URL=$API_URL BUILD_STANDALONE=true
RUN npm run build

FROM node:22-bookworm-slim
WORKDIR /app
ARG API_URL=http://api:8080
ENV NODE_ENV=production NEXT_TELEMETRY_DISABLED=1 HOSTNAME=0.0.0.0 PORT=3000 API_URL=$API_URL
COPY --from=build --chown=node:node /src/.next/standalone ./
COPY --from=build --chown=node:node /src/.next/static ./.next/static
# The map.
COPY --from=build --chown=node:node /src/public ./public
USER node
EXPOSE 3000
CMD ["node", "server.js"]
