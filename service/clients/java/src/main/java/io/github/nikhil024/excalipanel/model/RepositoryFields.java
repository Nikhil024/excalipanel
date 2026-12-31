// Made by service/clients/generate.mjs from the description of the API. Changes belong there.
package io.github.nikhil024.excalipanel.model;

import com.fasterxml.jackson.databind.JsonNode;
import java.util.List;
import java.util.Map;

public final class RepositoryFields extends Thing {
    public String branch() {
        return read("branch", String.class);
    }

    public RepositoryFields branch(String value) {
        put("branch", value);
        return this;
    }

    public String name() {
        return read("name", String.class);
    }

    public RepositoryFields name(String value) {
        put("name", value);
        return this;
    }

    /** Where it is on the web. */
    public String url() {
        return read("url", String.class);
    }

    public RepositoryFields url(String value) {
        put("url", value);
        return this;
    }
}
