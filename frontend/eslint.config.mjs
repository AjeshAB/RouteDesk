import nextVitals from "eslint-config-next/core-web-vitals";
import nextTypescript from "eslint-config-next/typescript";
import prettier from "eslint-config-prettier/flat";

const config = [
  { ignores: [".next/", "next-env.d.ts", "src/lib/api/generated/"] },
  ...nextVitals,
  ...nextTypescript,
  prettier,
];

export default config;
