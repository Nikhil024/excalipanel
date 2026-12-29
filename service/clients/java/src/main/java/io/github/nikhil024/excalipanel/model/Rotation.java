// Made by service/clients/generate.mjs from the description of the API. Changes belong there.
package io.github.nikhil024.excalipanel.model;

import com.fasterxml.jackson.databind.JsonNode;
import java.util.List;
import java.util.Map;

/** How long the secret before goes on. */
public final class Rotation extends Thing {
    /** For so many hours it's signed with both secrets, up to 168. Without it only with the new one. */
    public Long hours() {
        return read("hours", Long.class);
    }

    public Rotation hours(Long value) {
        put("hours", value);
        return this;
    }
}
