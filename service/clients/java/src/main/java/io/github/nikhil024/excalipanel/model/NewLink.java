// Made by service/clients/generate.mjs from the description of the API. Changes belong there.
package io.github.nikhil024.excalipanel.model;

import com.fasterxml.jackson.databind.JsonNode;
import java.util.List;
import java.util.Map;

/** What's asked for to have a new link. It has a password in it, so it's never written anywhere. */
public final class NewLink extends Thing {
    public Long ends() {
        return read("ends", Long.class);
    }

    public NewLink ends(Long value) {
        put("ends", value);
        return this;
    }

    /** Also the files that are attached to these documents. */
    public Boolean files() {
        return read("files", Boolean.class);
    }

    public NewLink files(Boolean value) {
        put("files", value);
        return this;
    }

    public List<String> hosts() {
        return readList("hosts", String.class);
    }

    public NewLink hosts(List<String> value) {
        put("hosts", value);
        return this;
    }

    public Boolean inside() {
        return read("inside", Boolean.class);
    }

    public NewLink inside(Boolean value) {
        put("inside", value);
        return this;
    }

    public String name() {
        return read("name", String.class);
    }

    public NewLink name(String value) {
        put("name", value);
        return this;
    }

    public String password() {
        return read("password", String.class);
    }

    public NewLink password(String value) {
        put("password", value);
        return this;
    }

    public Source source() {
        return read("source", Source.class);
    }

    public NewLink source(Source value) {
        put("source", value);
        return this;
    }

    public View view() {
        return read("view", View.class);
    }

    public NewLink view(View value) {
        put("view", value);
        return this;
    }

    public Scope what() {
        return read("what", Scope.class);
    }

    public NewLink what(Scope value) {
        put("what", value);
        return this;
    }

    /** Also the contracts, channels and documents that are about what it shows. */
    public Boolean written() {
        return read("written", Boolean.class);
    }

    public NewLink written(Boolean value) {
        put("written", value);
        return this;
    }
}
