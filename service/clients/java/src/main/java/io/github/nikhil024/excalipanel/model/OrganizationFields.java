// Made by service/clients/generate.mjs from the description of the API. Changes belong there.
package io.github.nikhil024.excalipanel.model;

import com.fasterxml.jackson.databind.JsonNode;
import java.util.List;
import java.util.Map;

public final class OrganizationFields extends Thing {
    public String name() {
        return read("name", String.class);
    }

    public OrganizationFields name(String value) {
        put("name", value);
        return this;
    }

    public SettingsFields settings() {
        return read("settings", SettingsFields.class);
    }

    public OrganizationFields settings(SettingsFields value) {
        put("settings", value);
        return this;
    }
}
