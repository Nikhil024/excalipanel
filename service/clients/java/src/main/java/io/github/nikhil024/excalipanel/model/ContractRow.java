// Made by service/clients/generate.mjs from the description of the API. Changes belong there.
package io.github.nikhil024.excalipanel.model;

import com.fasterxml.jackson.databind.JsonNode;
import java.util.List;
import java.util.Map;

/** A contract without its text, which can be long. */
public final class ContractRow extends Thing {
    public List<String> consumers() {
        return readList("consumers", String.class);
    }

    public ContractRow consumers(List<String> value) {
        put("consumers", value);
        return this;
    }

    public Long created() {
        return read("created", Long.class);
    }

    public ContractRow created(Long value) {
        put("created", value);
        return this;
    }

    public String description() {
        return read("description", String.class);
    }

    public ContractRow description(String value) {
        put("description", value);
        return this;
    }

    public String id() {
        return read("id", String.class);
    }

    public ContractRow id(String value) {
        put("id", value);
        return this;
    }

    public ContractKind kind() {
        return read("kind", ContractKind.class);
    }

    public ContractRow kind(ContractKind value) {
        put("kind", value);
        return this;
    }

    public String name() {
        return read("name", String.class);
    }

    public ContractRow name(String value) {
        put("name", value);
        return this;
    }

    public List<String> providers() {
        return readList("providers", String.class);
    }

    public ContractRow providers(List<String> value) {
        put("providers", value);
        return this;
    }

    public List<Address> servers() {
        return readList("servers", Address.class);
    }

    public ContractRow servers(List<Address> value) {
        put("servers", value);
        return this;
    }

    /** How long its text is, in bytes. */
    public Long size() {
        return read("size", Long.class);
    }

    public ContractRow size(Long value) {
        put("size", value);
        return this;
    }

    public Long updated() {
        return read("updated", Long.class);
    }

    public ContractRow updated(Long value) {
        put("updated", value);
        return this;
    }

    public String url() {
        return read("url", String.class);
    }

    public ContractRow url(String value) {
        put("url", value);
        return this;
    }

    public String version() {
        return read("version", String.class);
    }

    public ContractRow version(String value) {
        put("version", value);
        return this;
    }
}
