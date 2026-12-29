// Made by service/clients/generate.mjs from the description of the API. Changes belong there.
package io.github.nikhil024.excalipanel.model;

import com.fasterxml.jackson.databind.JsonNode;
import java.util.List;
import java.util.Map;

public final class LandscapeFields extends Thing {
    public String defaultDomain() {
        return read("defaultDomain", String.class);
    }

    public LandscapeFields defaultDomain(String value) {
        put("defaultDomain", value);
        return this;
    }

    public String description() {
        return read("description", String.class);
    }

    public LandscapeFields description(String value) {
        put("description", value);
        return this;
    }

    public String name() {
        return read("name", String.class);
    }

    public LandscapeFields name(String value) {
        put("name", value);
        return this;
    }
}
