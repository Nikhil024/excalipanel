// Made by service/clients/generate.mjs from the description of the API. Changes belong there.
package io.github.nikhil024.excalipanel.model;

import com.fasterxml.jackson.databind.JsonNode;
import java.util.List;
import java.util.Map;

public final class Link extends Thing {
    public String id() {
        return read("id", String.class);
    }

    public Link id(String value) {
        put("id", value);
        return this;
    }

    public String name() {
        return read("name", String.class);
    }

    public Link name(String value) {
        put("name", value);
        return this;
    }

    /** An address or a local path. */
    public String url() {
        return read("url", String.class);
    }

    public Link url(String value) {
        put("url", value);
        return this;
    }
}
