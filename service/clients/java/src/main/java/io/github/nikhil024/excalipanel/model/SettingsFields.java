// Made by service/clients/generate.mjs from the description of the API. Changes belong there.
package io.github.nikhil024.excalipanel.model;

import com.fasterxml.jackson.databind.JsonNode;
import java.util.List;
import java.util.Map;

/** Which decisions of the organization to change. Those that are left out stay. */
public final class SettingsFields extends Thing {
    public Boolean ai() {
        return read("ai", Boolean.class);
    }

    public SettingsFields ai(Boolean value) {
        put("ai", value);
        return this;
    }

    public List<String> aiModels() {
        return readList("aiModels", String.class);
    }

    public SettingsFields aiModels(List<String> value) {
        put("aiModels", value);
        return this;
    }

    /** Only a person changes this. */
    public String assistants() {
        return read("assistants", String.class);
    }

    public SettingsFields assistants(String value) {
        put("assistants", value);
        return this;
    }

    public Boolean editorsInvite() {
        return read("editorsInvite", Boolean.class);
    }

    public SettingsFields editorsInvite(Boolean value) {
        put("editorsInvite", value);
        return this;
    }

    public Boolean editorsShare() {
        return read("editorsShare", Boolean.class);
    }

    public SettingsFields editorsShare(Boolean value) {
        put("editorsShare", value);
        return this;
    }

    /** Only a person changes this. */
    public Boolean integrations() {
        return read("integrations", Boolean.class);
    }

    public SettingsFields integrations(Boolean value) {
        put("integrations", value);
        return this;
    }

    /** `curved`, `straight` or `orthogonal`. */
    public String line() {
        return read("line", String.class);
    }

    public SettingsFields line(String value) {
        put("line", value);
        return this;
    }

    public Boolean links() {
        return read("links", Boolean.class);
    }

    public SettingsFields links(Boolean value) {
        put("links", value);
        return this;
    }
}
