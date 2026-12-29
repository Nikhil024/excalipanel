// Made by service/clients/generate.mjs from the description of the API. Changes belong there.
package io.github.nikhil024.excalipanel.model;

import com.fasterxml.jackson.databind.JsonNode;
import java.util.List;
import java.util.Map;

public final class Secret extends Thing {
    /** Missing if it's the same request again, with an `Idempotency-Key`. */
    public String secret() {
        return read("secret", String.class);
    }

    public Secret secret(String value) {
        put("secret", value);
        return this;
    }
}
